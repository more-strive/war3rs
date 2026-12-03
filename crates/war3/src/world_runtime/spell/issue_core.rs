//! S8：`IssuePt_Core@0x6f1e94b0` / `IssueTgt_Core@0x6f1e9710` 两核逐位路由。
//!
//! 证据（`docs/evidence/e0310.md` 增补二 事实五；`e0310-e0309-e0308-e0247-closure.txt`
//! §Q1 的 Q3–Q14／G2–G17／R4b–R4x 向量）：记 `slot`＝第 2 核参（发令玩家槽）、
//! `owner`＝`unit->vt[0x64/4]()`、`F=GetOrderFlags(bar; orderId)`：
//!
//! **点核**：`UI/bar` 空 → 0；`F==0`（未注册 id）→ `gate620`∈{0,0xdc} 则
//! `COrderTarget(edx=slot; [0,0,x*,y*,0,0])` 提交后**返 0**（「已下发但返 false」）；
//! `else F&=0x3ff`：`F&2` → 同门，`F&4` 走 `COrderTarget` 否则 `COrderPoint`，提交返 1；
//! `(F&2)==0 && F&8` → 以 `owner` 代 `slot` 过门、`OrderErrorOk` 后 `COrderPoint`，
//! 提交**返 0**；其余（`0x10`/`0x1` 等）→ 0 不进门。
//!
//! **目标核**：`F==0` → 尾段；`F&=0x3ff`：`(F&6)!=0` 时先 `gate830`，命中 → `COrderTarget`
//! 提交返 1；否则 `(F&2)==0 → 0`，否则 `gate620` 过 `OrderErrorOk` → `F&4` 则
//! `COrderTarget`（**目标置空**）否则 `COrderPoint`（**降级点订单**）提交返 1，门拒 → 尾段；
//! `(F&6)==0` 无 `0x80` → 尾段，有 `0x80` → `gate830` 过则直发返 1 否则尾段；
//! 尾段：重取 `pos`、`gate830`∈{0,0xdc} → `COrderTarget(slot; [0,widget,&pos,0,0])` 提交返 1。
//!
//! **产品近似（`U-S19`）**：`Unit_CanIssuePt/Tgt` 的逐能力 `vt+0x25c/0x260` 订单匹配谓词
//! 与「取全链最小错误码」的归并次序未逐句建模；本模块只承载两核的**路由骨架**，门值由
//! 调用方（桥＝全链三重禁用门归并；测试＝钩子）给出。

/// 构造函数族（四类 `COrder*_Ctor`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtorKind {
    /// `COrderTarget_Ctor@0x6f67e640`（`[0, widget, &x, &y, obj, 0]`）。
    Target,
    /// `COrderPoint_Ctor@0x6f673990`（`[0, &x, &y, obj]`）。
    Point,
    /// `COrderWidget_Ctor@0x6f67e540`（`[0, widget, instant, &x, &y, 0, 0]`）。
    Widget,
    /// `COrderImm_Ctor@0x6f673200`（`[0]`）。
    Imm,
}

/// 构造实参快照（对拍用；`target_null` 标「目标置空」形、`obj_present` 标 `obj` 槽非空）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CtorArgs {
    pub kind: CtorKind,
    pub order_id: u32,
    pub slot: u32,
    /// 目标 widget（`Target`/`Widget` 形；`None`＝置空）。
    pub widget: Option<i32>,
    /// 点坐标（`Point`/`Target`/`Widget` 形）。
    pub point: Option<(f32, f32)>,
    /// `instant` 实参（`Widget` 形）。
    pub instant: bool,
    /// `obj` 槽是否非空（群组核会带组对象）。
    pub obj_present: bool,
}

impl CtorArgs {
    pub fn target(order_id: u32, slot: u32, widget: Option<i32>, x: f32, y: f32) -> Self {
        CtorArgs {
            kind: CtorKind::Target,
            order_id,
            slot,
            widget,
            point: Some((x, y)),
            instant: false,
            obj_present: false,
        }
    }
    pub fn point(order_id: u32, slot: u32, x: f32, y: f32) -> Self {
        CtorArgs {
            kind: CtorKind::Point,
            order_id,
            slot,
            widget: None,
            point: Some((x, y)),
            instant: false,
            obj_present: false,
        }
    }
    /// `COrderWidget_Ctor` 形（`[0, widget, instant, &x, &y, 0, 0]`；`widget: None`＝置 0）。
    pub fn widget(
        order_id: u32,
        slot: u32,
        widget: Option<i32>,
        instant: bool,
        x: f32,
        y: f32,
    ) -> Self {
        CtorArgs {
            kind: CtorKind::Widget,
            order_id,
            slot,
            widget,
            point: Some((x, y)),
            instant,
            obj_present: false,
        }
    }
    /// `COrderImm_Ctor` 形（`[0]`）。
    pub fn imm(order_id: u32, slot: u32) -> Self {
        CtorArgs {
            kind: CtorKind::Imm,
            order_id,
            slot,
            widget: None,
            point: None,
            instant: false,
            obj_present: false,
        }
    }
    /// 群组核：`obj` 槽（组对象）非空。
    pub fn with_obj(mut self) -> Self {
        self.obj_present = true;
        self
    }
}

/// 两核的可观察动作（门调用／构造／提交），顺序即真字节调用序。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IssueAction {
    /// `Unit_CanIssuePt@0x6f680620`。
    GatePt { order_id: u32, slot: u32 },
    /// `Unit_CanIssueTgt@0x6f680830`。
    GateTgt { order_id: u32, slot: u32 },
    /// `Unit_CanIssueImm@0x6f680540`。
    GateImm { order_id: u32, slot: u32 },
    /// `Unit_CanIssueWidgetPt@0x6f6806d0`。
    GateWidgetPt { order_id: u32, slot: u32 },
    /// `Unit_CanIssueWidgetTgt@0x6f680780`。
    GateWidgetTgt { order_id: u32, slot: u32 },
    /// `BuildOrder_Core@0x6f651920`。
    BuildCore { order_id: u32 },
    /// `COrder*_Ctor`。
    Ctor(CtorArgs),
    /// `Unit_SubmitOrder@0x6f662bf0`。
    Submit { order_id: u32 },
}

/// 门值供给（桥＝三重禁用门归并；测试＝显式钩子）。全部返 `Unit_CanIssue*` 原始错误码。
pub trait OrderGates {
    fn can_issue_pt(&mut self, order_id: u32, slot: u32, x: f32, y: f32) -> u32;
    fn can_issue_tgt(&mut self, order_id: u32, slot: u32, widget: i32) -> u32;
    fn can_issue_imm(&mut self, order_id: u32, slot: u32) -> u32;
    fn can_issue_widget_pt(
        &mut self,
        order_id: u32,
        slot: u32,
        x: f32,
        y: f32,
        instant: bool,
    ) -> u32;
    fn can_issue_widget_tgt(&mut self, order_id: u32, slot: u32, widget: i32, instant: bool)
        -> u32;
    /// `BuildOrder_Core@0x6f651920` 返回码（仅 `0`/`0x45` 放行）。
    fn build_core(&mut self, _order_id: u32) -> u32 {
        0
    }
}

/// `OrderErrorOk@0x6f1f1930`：只放行 `0`／`0xdc`。
pub fn order_error_ok(err: u32) -> bool {
    err == 0 || err == 0xDC
}

/// 门调用＋记录（`gate` 决定调哪个门），返回原始错误码。
fn gate_pt(
    g: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    id: u32,
    slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    log.push(IssueAction::GatePt { order_id: id, slot });
    g.can_issue_pt(id, slot, x, y)
}

fn gate_tgt(
    g: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    id: u32,
    slot: u32,
    widget: i32,
) -> u32 {
    log.push(IssueAction::GateTgt { order_id: id, slot });
    g.can_issue_tgt(id, slot, widget)
}

/// 构造＋提交（两核共用）。
pub fn ctor_and_submit(log: &mut Vec<IssueAction>, args: CtorArgs) {
    log.push(IssueAction::Ctor(args));
    log.push(IssueAction::Submit {
        order_id: args.order_id,
    });
}

/// `IssuePt_Core@0x6f1e94b0(unit, slot, 0, orderId, x*, y*)`。
#[allow(clippy::too_many_arguments)]
pub fn issue_pt_core(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    ui_ok: bool,
    bar_ok: bool,
    flags: u32,
    order_id: u32,
    slot: u32,
    owner_slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    if !ui_ok || !bar_ok {
        return 0;
    }
    // F==0：未注册 id —— 门过即下发，但返 0。
    if flags == 0 {
        if order_error_ok(gate_pt(gates, log, order_id, slot, x, y)) {
            ctor_and_submit(log, CtorArgs::target(order_id, slot, None, x, y));
        }
        return 0;
    }
    let f = flags & super::command_bar::ORDER_FLAG_ROUTE_MASK;
    if f & super::command_bar::ORDER_FLAG_POINT != 0 {
        if !order_error_ok(gate_pt(gates, log, order_id, slot, x, y)) {
            return 0;
        }
        let args = if f & super::command_bar::ORDER_FLAG_SPECIAL_POINT != 0 {
            CtorArgs::target(order_id, slot, None, x, y)
        } else {
            CtorArgs::point(order_id, slot, x, y)
        };
        ctor_and_submit(log, args);
        return 1;
    }
    if f & super::command_bar::ORDER_FLAG_BUILDING != 0 {
        let err = gate_pt(gates, log, order_id, owner_slot, x, y);
        if !order_error_ok(err) {
            return 0;
        }
        ctor_and_submit(log, CtorArgs::point(order_id, owner_slot, x, y));
        return 0;
    }
    0
}

/// 目标核尾段：`gate830` 过则 `COrderTarget(slot; [0,widget,&pos,0,0])` 提交返 1。
#[allow(clippy::too_many_arguments)]
fn tgt_tail(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    order_id: u32,
    slot: u32,
    widget: i32,
    x: f32,
    y: f32,
) -> u32 {
    if order_error_ok(gate_tgt(gates, log, order_id, slot, widget)) {
        ctor_and_submit(log, CtorArgs::target(order_id, slot, Some(widget), x, y));
        1
    } else {
        0
    }
}

/// `IssueTgt_Core@0x6f1e9710(unit, slot, 0, orderId, widget)`；`pos`＝目标位置。
#[allow(clippy::too_many_arguments)]
pub fn issue_tgt_core(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    ui_ok: bool,
    bar_ok: bool,
    flags: u32,
    order_id: u32,
    slot: u32,
    widget: i32,
    x: f32,
    y: f32,
) -> u32 {
    if !ui_ok || !bar_ok {
        return 0;
    }
    if flags == 0 {
        return tgt_tail(gates, log, order_id, slot, widget, x, y);
    }
    let f = flags & super::command_bar::ORDER_FLAG_ROUTE_MASK;
    if f & 0x6 != 0 {
        if order_error_ok(gate_tgt(gates, log, order_id, slot, widget)) {
            ctor_and_submit(log, CtorArgs::target(order_id, slot, Some(widget), x, y));
            return 1;
        }
        if f & super::command_bar::ORDER_FLAG_POINT == 0 {
            return 0;
        }
        let err = gate_pt(gates, log, order_id, slot, x, y);
        if !order_error_ok(err) {
            return tgt_tail(gates, log, order_id, slot, widget, x, y);
        }
        let args = if f & super::command_bar::ORDER_FLAG_SPECIAL_POINT != 0 {
            CtorArgs::target(order_id, slot, None, x, y)
        } else {
            CtorArgs::point(order_id, slot, x, y)
        };
        ctor_and_submit(log, args);
        return 1;
    }
    if f & super::command_bar::ORDER_FLAG_TAIL_RECHECK != 0
        && order_error_ok(gate_tgt(gates, log, order_id, slot, widget))
    {
        ctor_and_submit(log, CtorArgs::target(order_id, slot, Some(widget), x, y));
        return 1;
    }
    tgt_tail(gates, log, order_id, slot, widget, x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 固定门值钩子（`gate_pt`/`gate_tgt` 各自一个返回码）。
    struct Fixed {
        pt: u32,
        tgt: u32,
    }
    impl OrderGates for Fixed {
        fn can_issue_pt(&mut self, _: u32, _: u32, _: f32, _: f32) -> u32 {
            self.pt
        }
        fn can_issue_tgt(&mut self, _: u32, _: u32, _: i32) -> u32 {
            self.tgt
        }
        fn can_issue_imm(&mut self, _: u32, _: u32) -> u32 {
            0
        }
        fn can_issue_widget_pt(&mut self, _: u32, _: u32, _: f32, _: f32, _: bool) -> u32 {
            0
        }
        fn can_issue_widget_tgt(&mut self, _: u32, _: u32, _: i32, _: bool) -> u32 {
            0
        }
    }

    fn kinds(log: &[IssueAction]) -> Vec<&'static str> {
        log.iter()
            .map(|a| match a {
                IssueAction::GatePt { .. } => "pt",
                IssueAction::GateTgt { .. } => "tgt",
                IssueAction::GateImm { .. } => "imm",
                IssueAction::GateWidgetPt { .. } => "wpt",
                IssueAction::GateWidgetTgt { .. } => "wtgt",
                IssueAction::BuildCore { .. } => "build",
                IssueAction::Ctor(_) => "ctor",
                IssueAction::Submit { .. } => "submit",
            })
            .collect()
    }

    #[test]
    fn point_core_routes_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Fixed { pt: 0, tgt: 0 };
        // 真字节 Q4：flags 2 → gate620 → ctor_point → 1。
        assert_eq!(
            issue_pt_core(&mut g, &mut log, true, true, 2, 0xD00F4, 3, 2, 1.0, 2.0),
            1
        );
        assert_eq!(kinds(&log), vec!["pt", "ctor", "submit"]);
        assert_eq!(
            log[1],
            IssueAction::Ctor(CtorArgs::point(0xD00F4, 3, 1.0, 2.0))
        );
        // 真字节 Q5：flags 6 → ctor_target。
        log.clear();
        assert_eq!(
            issue_pt_core(&mut g, &mut log, true, true, 6, 0xD00F4, 3, 2, 1.0, 2.0),
            1
        );
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                kind: CtorKind::Target,
                ..
            })
        ));
        // 真字节 Q3：flags 0（未注册）→ 已下发但返 0。
        log.clear();
        assert_eq!(
            issue_pt_core(&mut g, &mut log, true, true, 0, 0xD0142, 3, 2, 1.0, 2.0),
            0
        );
        assert_eq!(kinds(&log), vec!["pt", "ctor", "submit"]);
        // 真字节 Q6：flags 8 → 以 owner 代 slot、提交但返 0。
        log.clear();
        assert_eq!(
            issue_pt_core(&mut g, &mut log, true, true, 8, 0xD0012, 3, 2, 1.0, 2.0),
            0
        );
        assert_eq!(
            log[0],
            IssueAction::GatePt {
                order_id: 0xD0012,
                slot: 2
            }
        );
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs { slot: 2, .. })
        ));
        // 真字节 Q11：flags 16 / 1 → 不进门。
        for f in [16u32, 1] {
            log.clear();
            assert_eq!(
                issue_pt_core(&mut g, &mut log, true, true, f, 0xD0012, 3, 2, 1.0, 2.0),
                0
            );
            assert!(log.is_empty(), "flags {f} 不进门");
        }
        // 门拒：flags 2 gate=9 → 0 且无构造。
        log.clear();
        let mut g9 = Fixed { pt: 9, tgt: 0 };
        assert_eq!(
            issue_pt_core(&mut g9, &mut log, true, true, 2, 0xD0012, 3, 2, 1.0, 2.0),
            0
        );
        assert_eq!(kinds(&log), vec!["pt"]);
        // UI/bar 空 → 0、零调用。
        log.clear();
        assert_eq!(
            issue_pt_core(&mut g, &mut log, false, true, 2, 0xD0012, 3, 2, 1.0, 2.0),
            0
        );
        assert!(log.is_empty());
    }

    #[test]
    fn target_core_routes_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Fixed { pt: 0, tgt: 0 };
        // R4g：attack F=0x28006：gate830 → ctor_target → 1。
        assert_eq!(
            issue_tgt_core(&mut g, &mut log, true, true, 0x28006, 0xD000F, 2, 0x77, 300.0, 400.0),
            1
        );
        assert_eq!(kinds(&log), vec!["tgt", "ctor", "submit"]);
        // R4j：stop F=1（无 bit1/bit2/bit7）→ 尾段一次 gate830 → ctor_target → 1。
        log.clear();
        assert_eq!(
            issue_tgt_core(&mut g, &mut log, true, true, 1, 0xD0004, 2, 0x77, 300.0, 400.0),
            1
        );
        assert_eq!(kinds(&log), vec!["tgt", "ctor", "submit"]);
        // R4q：move F=6，gate830=5、gate620=0 → 目标置空。
        log.clear();
        let mut g5 = Fixed { pt: 0, tgt: 5 };
        assert_eq!(
            issue_tgt_core(&mut g5, &mut log, true, true, 6, 0xD0012, 2, 0x77, 300.0, 400.0),
            1
        );
        assert_eq!(kinds(&log), vec!["tgt", "pt", "ctor", "submit"]);
        assert!(matches!(
            log[2],
            IssueAction::Ctor(CtorArgs {
                kind: CtorKind::Target,
                widget: None,
                ..
            })
        ));
        // R4r：attackground F=bit1 only，双门后降级点订单。
        log.clear();
        assert_eq!(
            issue_tgt_core(
                &mut g5, &mut log, true, true, 0x100_0002, 0xD0010, 2, 0x77, 300.0, 400.0
            ),
            1
        );
        assert!(matches!(
            log[2],
            IssueAction::Ctor(CtorArgs {
                kind: CtorKind::Point,
                ..
            })
        ));
        // R4s：stop F=1、gate830=5 → 仅一次 gate830、返 0。
        log.clear();
        assert_eq!(
            issue_tgt_core(&mut g5, &mut log, true, true, 1, 0xD0004, 2, 0x77, 300.0, 400.0),
            0
        );
        assert_eq!(kinds(&log), vec!["tgt"]);
        // flags 0 → 直接尾段（一次 gate830）。
        log.clear();
        assert_eq!(
            issue_tgt_core(&mut g, &mut log, true, true, 0, 0xD0142, 2, 0x77, 300.0, 400.0),
            1
        );
        assert_eq!(kinds(&log), vec!["tgt", "ctor", "submit"]);
        // 0x80 位：gate830 过 → 直发；不过 → 尾段复检（两次 gate830）。
        log.clear();
        assert_eq!(
            issue_tgt_core(&mut g, &mut log, true, true, 0x80, 0xD0004, 3, 0x77, 300.0, 400.0),
            1
        );
        assert_eq!(kinds(&log), vec!["tgt", "ctor", "submit"]);
        log.clear();
        assert_eq!(
            issue_tgt_core(&mut g5, &mut log, true, true, 0x80, 0xD0004, 3, 0x77, 300.0, 400.0),
            0
        );
        assert_eq!(kinds(&log), vec!["tgt", "tgt"]);
    }
}
