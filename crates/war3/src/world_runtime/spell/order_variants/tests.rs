use super::*;
use std::collections::BTreeMap;

/// 测试钩子：各族一个固定码；群组立即可选按槽覆盖。
#[derive(Default)]
struct Hooks {
    pt: u32,
    tgt: u32,
    imm: u32,
    wpt: u32,
    wtgt: u32,
    build: u32,
    imm_by_slot: BTreeMap<u32, u32>,
    /// 前 N 次 `gate620` 调用固定返 5（模拟「个别单位不可令」）。
    pt_fail_first: u32,
    pt_calls: u32,
}

impl OrderGates for Hooks {
    fn can_issue_pt(&mut self, _: u32, _: u32, _: f32, _: f32) -> u32 {
        self.pt_calls += 1;
        if self.pt_calls <= self.pt_fail_first {
            5
        } else {
            self.pt
        }
    }
    fn can_issue_tgt(&mut self, _: u32, _: u32, _: i32) -> u32 {
        self.tgt
    }
    fn can_issue_imm(&mut self, _: u32, slot: u32) -> u32 {
        self.imm_by_slot.get(&slot).copied().unwrap_or(self.imm)
    }
    fn can_issue_widget_pt(&mut self, _: u32, _: u32, _: f32, _: f32, _: bool) -> u32 {
        self.wpt
    }
    fn can_issue_widget_tgt(&mut self, _: u32, _: u32, _: i32, _: bool) -> u32 {
        self.wtgt
    }
    fn build_core(&mut self, _: u32) -> u32 {
        self.build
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

fn submits(log: &[IssueAction]) -> usize {
    log.iter()
        .filter(|a| matches!(a, IssueAction::Submit { .. }))
        .count()
}

const MOVE: u32 = 0xD0012;
const ATTA: u32 = 0xD000F;
const STOP: u32 = 0xD0004;

#[test]
fn build_variant_true_byte_vectors() {
    let mut log = Vec::new();
    let mut g = Hooks::default();
    // B1：build_core=0 → gate620 → ctor_point(slot=owner) → submit → 1。
    assert_eq!(
        issue_build_order_by_id(&mut g, &mut log, true, 0x6862_6172, 2, 1234.0, -567.0),
        1
    );
    assert_eq!(kinds(&log), vec!["build", "pt", "ctor", "submit"]);
    assert!(matches!(
        log[2],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Point,
            slot: 2,
            ..
        })
    ));
    // B4：0x45 也放行。
    log.clear();
    let mut g45 = Hooks {
        build: 0x45,
        ..Default::default()
    };
    assert_eq!(
        issue_build_order_by_id(&mut g45, &mut log, true, 0x6862_6172, 2, 1.0, 2.0),
        1
    );
    assert_eq!(submits(&log), 1);
    // B5/B5b：0xdc / 7 都在 Build 里被拒。
    for rc in [0xDCu32, 7] {
        log.clear();
        let mut gr = Hooks {
            build: rc,
            ..Default::default()
        };
        assert_eq!(
            issue_build_order_by_id(&mut gr, &mut log, true, 0x6862_6172, 2, 1.0, 2.0),
            0
        );
        assert_eq!(kinds(&log), vec!["build"], "build rc {rc:#x}");
    }
    // B7：gate620=0xdc 在 Build 里是拒（严格 0）。
    log.clear();
    let mut gdc = Hooks {
        pt: 0xDC,
        ..Default::default()
    };
    assert_eq!(
        issue_build_order_by_id(&mut gdc, &mut log, true, 0x6862_6172, 2, 1.0, 2.0),
        0
    );
    assert_eq!(kinds(&log), vec!["build", "pt"]);
    // B3：单位空 → 零调用。
    log.clear();
    assert_eq!(
        issue_build_order_by_id(&mut g, &mut log, false, 0x6862_6172, 2, 1.0, 2.0),
        0
    );
    assert!(log.is_empty());
    // B2：未知名 → 0、零调用。
    assert_eq!(
        issue_build_order(&mut g, &mut log, true, "no-such-order", 2, 1.0, 2.0),
        0
    );
    assert!(log.is_empty());
    // 名形转发（'hfoo' 不在静态表 → 用 'build' 验转发）。
    assert_eq!(
        issue_build_order(&mut g, &mut log, true, "build", 2, 1.0, 2.0),
        1
    );
    assert_eq!(kinds(&log), vec!["build", "pt", "ctor", "submit"]);
}

#[test]
fn instant_variants_true_byte_vectors() {
    let mut log = Vec::new();
    let mut g = Hooks::default();
    // P2：wpt=0 → widget(instant) → 1。
    assert_eq!(
        issue_instant_point_order_by_id(&mut g, &mut log, true, ATTA, 2, 1.0, 2.0),
        1
    );
    assert_eq!(kinds(&log), vec!["wpt", "ctor", "submit"]);
    assert!(matches!(
        log[1],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Widget,
            instant: true,
            ..
        })
    ));
    // P6：0xdc 放行。
    log.clear();
    let mut gdc = Hooks {
        wpt: 0xDC,
        ..Default::default()
    };
    assert_eq!(
        issue_instant_point_order_by_id(&mut gdc, &mut log, true, ATTA, 2, 1.0, 2.0),
        1
    );
    // P5：其余码拒。
    log.clear();
    let mut g9 = Hooks {
        wpt: 9,
        ..Default::default()
    };
    assert_eq!(
        issue_instant_point_order_by_id(&mut g9, &mut log, true, ATTA, 2, 1.0, 2.0),
        0
    );
    assert_eq!(kinds(&log), vec!["wpt"]);
    // P3：单位空 → 零调用。
    log.clear();
    assert_eq!(
        issue_instant_point_order_by_id(&mut g, &mut log, false, ATTA, 2, 1.0, 2.0),
        0
    );
    assert!(log.is_empty());

    // T2：wtgt=0 → 直发，目标 widget 入构造。
    log.clear();
    assert_eq!(
        issue_instant_target_order_by_id(&mut g, &mut log, true, ATTA, 2, Some(0x77), 300.0, 400.0),
        1
    );
    assert_eq!(kinds(&log), vec!["wtgt", "ctor", "submit"]);
    assert!(matches!(
        log[1],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Widget,
            widget: Some(0x77),
            instant: true,
            ..
        })
    ));
    // T3：0xdc 也直发。
    log.clear();
    let mut gdc = Hooks {
        wtgt: 0xDC,
        ..Default::default()
    };
    assert_eq!(
        issue_instant_target_order_by_id(&mut gdc, &mut log, true, ATTA, 2, Some(0x77), 1.0, 2.0),
        1
    );
    assert_eq!(kinds(&log), vec!["wtgt", "ctor", "submit"]);
    // T4：目标空 → 仍下发（位置取单位位）。
    log.clear();
    assert_eq!(
        issue_instant_target_order_by_id(&mut g, &mut log, true, ATTA, 2, None, 100.0, 200.0),
        1
    );
    assert!(matches!(
        log[1],
        IssueAction::Ctor(CtorArgs {
            widget: None,
            point: Some((100.0, 200.0)),
            ..
        })
    ));
    // T5/T6：wtgt 非 0/0xdc → 降级即时点。
    log.clear();
    let mut g7 = Hooks {
        wtgt: 7,
        ..Default::default()
    };
    assert_eq!(
        issue_instant_target_order_by_id(
            &mut g7,
            &mut log,
            true,
            ATTA,
            2,
            Some(0x77),
            300.0,
            400.0
        ),
        1
    );
    assert_eq!(kinds(&log), vec!["wtgt", "wpt", "ctor", "submit"]);
    // T7：降级门 4 → 0。
    log.clear();
    let mut g74 = Hooks {
        wtgt: 7,
        wpt: 4,
        ..Default::default()
    };
    assert_eq!(
        issue_instant_target_order_by_id(&mut g74, &mut log, true, ATTA, 2, Some(0x77), 1.0, 2.0),
        0
    );
    assert_eq!(kinds(&log), vec!["wtgt", "wpt"]);
}

#[test]
fn neutral_variants_true_byte_vectors() {
    let mut log = Vec::new();
    let mut g = Hooks::default();
    // N3：slot=[player+0x30] → imm 构造。
    assert_eq!(
        issue_neutral_immediate_order_by_id(&mut g, &mut log, true, true, ATTA, 3),
        1
    );
    assert_eq!(kinds(&log), vec!["imm", "ctor", "submit"]);
    assert!(matches!(
        log[1],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Imm,
            slot: 3,
            ..
        })
    ));
    // N4：slot 200 不校验。
    log.clear();
    assert_eq!(
        issue_neutral_immediate_order_by_id(&mut g, &mut log, true, true, ATTA, 200),
        1
    );
    // N6：0xdc 放行；N7：5 拒。
    log.clear();
    let mut gdc = Hooks {
        imm: 0xDC,
        ..Default::default()
    };
    assert_eq!(
        issue_neutral_immediate_order_by_id(&mut gdc, &mut log, true, true, ATTA, 3),
        1
    );
    log.clear();
    let mut g5 = Hooks {
        imm: 5,
        ..Default::default()
    };
    assert_eq!(
        issue_neutral_immediate_order_by_id(&mut g5, &mut log, true, true, ATTA, 3),
        0
    );
    assert_eq!(kinds(&log), vec!["imm"]);
    // N1/N2：player/unit 空。
    log.clear();
    assert_eq!(
        issue_neutral_immediate_order_by_id(&mut g, &mut log, false, true, ATTA, 3),
        0
    );
    assert_eq!(
        issue_neutral_immediate_order_by_id(&mut g, &mut log, true, false, ATTA, 3),
        0
    );
    assert!(log.is_empty());

    // Q3：flags 0（未注册）→ 已下发但返 0。
    log.clear();
    assert_eq!(
        issue_neutral_point_order_by_id(
            &mut g,
            &mut log,
            true,
            true,
            0,
            0x7A65_726F,
            3,
            2,
            1.0,
            2.0
        ),
        0
    );
    assert_eq!(kinds(&log), vec!["pt", "ctor", "submit"]);
    // Q4：flags 2 → 点构造、返 1。
    log.clear();
    assert_eq!(
        issue_neutral_point_order_by_id(&mut g, &mut log, true, true, 2, STOP, 3, 2, 1.0, 2.0),
        1
    );
    assert!(matches!(
        log[1],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Point,
            ..
        })
    ));
    // Q6：flags 8 → 以 owner 代 slot、返 0。
    log.clear();
    assert_eq!(
        issue_neutral_point_order_by_id(&mut g, &mut log, true, true, 8, STOP, 3, 2, 1.0, 2.0),
        0
    );
    assert_eq!(
        log[0],
        IssueAction::GatePt {
            order_id: STOP,
            slot: 2
        }
    );
    // Q11：flags 16/1 → 零调用。
    for f in [16u32, 1] {
        log.clear();
        assert_eq!(
            issue_neutral_point_order_by_id(&mut g, &mut log, true, true, f, STOP, 3, 2, 1.0, 2.0),
            0
        );
        assert!(log.is_empty(), "flags {f} 不进门");
    }
    // Q1/Q2：UI/bar 空 → 零调用。
    log.clear();
    assert_eq!(
        issue_neutral_point_order_by_id(&mut g, &mut log, false, true, 2, STOP, 3, 2, 1.0, 2.0),
        0
    );
    assert!(log.is_empty());

    // G7：flags 6、gate830=5、gate620=0 → 目标置空。
    log.clear();
    let mut g5t = Hooks {
        tgt: 5,
        ..Default::default()
    };
    assert_eq!(
        issue_neutral_target_order_by_id(
            &mut g5t, &mut log, true, true, 6, STOP, 3, 0x77, 300.0, 400.0
        ),
        1
    );
    assert!(matches!(
        log[2],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Target,
            widget: None,
            ..
        })
    ));
    // G8：flags 2 → 降级点订单。
    log.clear();
    assert_eq!(
        issue_neutral_target_order_by_id(
            &mut g5t, &mut log, true, true, 2, STOP, 3, 0x77, 300.0, 400.0
        ),
        1
    );
    assert!(matches!(
        log[2],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Point,
            ..
        })
    ));
    // G11：flags 0x80、gate830=5 → 复检后 0（两次门）。
    log.clear();
    assert_eq!(
        issue_neutral_target_order_by_id(
            &mut g5t, &mut log, true, true, 0x80, STOP, 3, 0x77, 1.0, 2.0
        ),
        0
    );
    assert_eq!(kinds(&log), vec!["tgt", "tgt"]);
    // G15/G16：目标/单位空。
    log.clear();
    assert_eq!(
        issue_neutral_target_order_by_id(&mut g, &mut log, true, true, 2, STOP, 3, 0x77, 1.0, 2.0),
        1
    );
}

#[test]
fn group_immediate_true_byte_vectors() {
    let mut log = Vec::new();
    let mut g = Hooks::default();
    // I3：3 单位 → 3 提交、返 1。
    let slots = [2u32, 3, 4];
    assert_eq!(
        group_immediate_order_by_id(&mut g, &mut log, true, &slots, ATTA),
        1
    );
    assert_eq!(submits(&log), 3);
    assert_eq!(
        kinds(&log),
        vec!["imm", "ctor", "submit", "imm", "ctor", "submit", "imm", "ctor", "submit"]
    );
    // I4：中间单位门=1 → 2 提交、仍返 1。
    log.clear();
    let mut g4 = Hooks::default();
    g4.imm_by_slot.insert(3, 1);
    assert_eq!(
        group_immediate_order_by_id(&mut g4, &mut log, true, &slots, ATTA),
        1
    );
    assert_eq!(submits(&log), 2);
    // I6：0xdc 在群组里是拒。
    log.clear();
    let mut g6 = Hooks::default();
    g6.imm_by_slot.insert(3, 0xDC);
    assert_eq!(
        group_immediate_order_by_id(&mut g6, &mut log, true, &slots, ATTA),
        1
    );
    assert_eq!(submits(&log), 2);
    // I5：全拒 → 0。
    log.clear();
    let mut g7 = Hooks {
        imm: 1,
        ..Default::default()
    };
    assert_eq!(
        group_immediate_order_by_id(&mut g7, &mut log, true, &slots, ATTA),
        0
    );
    assert_eq!(submits(&log), 0);
    // I7：15 单位无上限（max=-1）。
    log.clear();
    let many: Vec<u32> = (0..15).collect();
    let mut gall = Hooks::default();
    assert_eq!(
        group_immediate_order_by_id(&mut gall, &mut log, true, &many, ATTA),
        1
    );
    assert_eq!(submits(&log), 15);
    // I1/I2：组空。
    log.clear();
    assert_eq!(
        group_immediate_order_by_id(&mut g7, &mut log, false, &slots, ATTA),
        0
    );
    assert_eq!(
        group_immediate_order_by_id(&mut g7, &mut log, true, &[], ATTA),
        0
    );
    assert!(log.is_empty());
}

#[test]
fn group_point_true_byte_vectors() {
    let mut log = Vec::new();
    let mut g = Hooks::default();
    // PP3：flags 0、15 单位 → 12 提交、目标构造（带 obj）。
    assert_eq!(
        group_point_order_by_id(
            &mut g,
            &mut log,
            true,
            15,
            0,
            0x7A65_726F,
            2,
            1234.0,
            -567.0
        ),
        1
    );
    assert_eq!(submits(&log), 12, "12 人上限");
    assert!(matches!(
        log[1],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Target,
            obj_present: true,
            ..
        })
    ));
    // PP4：flags 2 → 点构造。
    log.clear();
    assert_eq!(
        group_point_order_by_id(&mut g, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
        1
    );
    assert!(matches!(
        log[1],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Point,
            obj_present: true,
            ..
        })
    ));
    // PP5：仅第 1 次门=5（其余 pt=0 放行）→ 11 提交、返 1（仍门 12 次）。
    log.clear();
    let mut g5 = Hooks {
        pt: 0,
        pt_fail_first: 1,
        ..Default::default()
    };
    assert_eq!(
        group_point_order_by_id(&mut g5, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
        1
    );
    assert_eq!(submits(&log), 11);
    assert_eq!(kinds(&log).iter().filter(|k| **k == "pt").count(), 12);
    // PP6：全拒 → 0。
    log.clear();
    let mut g5all = Hooks {
        pt: 5,
        ..Default::default()
    };
    assert_eq!(
        group_point_order_by_id(&mut g5all, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
        0
    );
    assert_eq!(submits(&log), 0);
    assert_eq!(kinds(&log), vec!["pt"; 12]);
    // PP7：0xdc 放行。
    log.clear();
    let mut gdc = Hooks {
        pt: 0xDC,
        ..Default::default()
    };
    assert_eq!(
        group_point_order_by_id(&mut gdc, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
        1
    );
    assert_eq!(submits(&log), 12);
    // PP1/PP2：组空。
    log.clear();
    assert_eq!(
        group_point_order_by_id(&mut g, &mut log, false, 15, 2, STOP, 2, 1.0, 2.0),
        0
    );
    assert_eq!(
        group_point_order_by_id(&mut g, &mut log, true, 0, 2, STOP, 2, 1.0, 2.0),
        0
    );
    assert!(log.is_empty());
}

#[test]
fn group_target_true_byte_vectors() {
    let mut log = Vec::new();
    let mut g = Hooks::default();
    // TT7：flags 0 → 12 提交。
    assert_eq!(
        group_target_order_by_id(
            &mut g,
            &mut log,
            true,
            15,
            Some(0x77),
            GroupTargetKind::Targetable,
            0,
            0x7A65_726F,
            2,
            300.0,
            400.0
        ),
        1
    );
    assert_eq!(submits(&log), 12);
    // TT14：flags 1 → 零调用、返 0。
    log.clear();
    assert_eq!(
        group_target_order_by_id(
            &mut g,
            &mut log,
            true,
            12,
            Some(0x77),
            GroupTargetKind::Targetable,
            1,
            STOP,
            2,
            1.0,
            2.0
        ),
        0
    );
    assert!(log.is_empty(), "群组核 flags=1 不进门");
    // TT9：flags 2、gate830=5、gate620=0 → 降级点构造。
    log.clear();
    let mut g5 = Hooks {
        tgt: 5,
        ..Default::default()
    };
    assert_eq!(
        group_target_order_by_id(
            &mut g5,
            &mut log,
            true,
            12,
            Some(0x77),
            GroupTargetKind::Targetable,
            2,
            STOP,
            2,
            300.0,
            400.0
        ),
        1
    );
    assert_eq!(submits(&log), 12);
    assert!(matches!(
        log[2],
        IssueAction::Ctor(CtorArgs {
            kind: super::super::issue_core::CtorKind::Point,
            obj_present: true,
            ..
        })
    ));
    // TT10：gate830=0xdc 不接受 → 走 gate620 降级。
    log.clear();
    let mut gdc = Hooks {
        tgt: 0xDC,
        ..Default::default()
    };
    assert_eq!(
        group_target_order_by_id(
            &mut gdc,
            &mut log,
            true,
            12,
            Some(0x77),
            GroupTargetKind::Targetable,
            2,
            STOP,
            2,
            1.0,
            2.0
        ),
        1
    );
    assert_eq!(kinds(&log)[..3], ["tgt", "pt", "ctor"]);
    // TT12：flags 4（无 bit1/bit7）、gate830=5 → 每单位一次门、不发单。
    log.clear();
    assert_eq!(
        group_target_order_by_id(
            &mut g5,
            &mut log,
            true,
            12,
            Some(0x77),
            GroupTargetKind::Targetable,
            4,
            STOP,
            2,
            1.0,
            2.0
        ),
        0
    );
    assert_eq!(kinds(&log), vec!["tgt"; 12]);
    // TT16：flags 0x84、gate830=5 → 每单位两次门（bit7 复检）。
    log.clear();
    assert_eq!(
        group_target_order_by_id(
            &mut g5,
            &mut log,
            true,
            12,
            Some(0x77),
            GroupTargetKind::Targetable,
            0x84,
            STOP,
            2,
            1.0,
            2.0
        ),
        0
    );
    assert_eq!(kinds(&log).len(), 24);
    // TT15：flags 0x80、gate830=0 → 直发。
    log.clear();
    let mut g0 = Hooks::default();
    assert_eq!(
        group_target_order_by_id(
            &mut g0,
            &mut log,
            true,
            12,
            Some(0x77),
            GroupTargetKind::Targetable,
            0x80,
            STOP,
            2,
            1.0,
            2.0
        ),
        1
    );
    assert_eq!(submits(&log), 12);
    // TT3/TT4/TT5：类型预检不合格 → 静默返 1、零回调。
    for kind in [
        GroupTargetKind::NoTypeRecord,
        GroupTargetKind::WrongTag,
        GroupTargetKind::NotTargetable,
    ] {
        log.clear();
        assert_eq!(
            group_target_order_by_id(
                &mut g0,
                &mut log,
                true,
                12,
                Some(0x77),
                kind,
                0,
                STOP,
                2,
                1.0,
                2.0
            ),
            1
        );
        assert!(log.is_empty(), "{kind:?} 应零回调");
    }
    // TT1/TT2/TT6：目标空 / 组空 / 空组。
    log.clear();
    assert_eq!(
        group_target_order_by_id(
            &mut g0,
            &mut log,
            true,
            12,
            None,
            GroupTargetKind::Targetable,
            0,
            STOP,
            2,
            1.0,
            2.0
        ),
        0
    );
    assert_eq!(
        group_target_order_by_id(
            &mut g0,
            &mut log,
            false,
            12,
            Some(0x77),
            GroupTargetKind::Targetable,
            0,
            STOP,
            2,
            1.0,
            2.0
        ),
        0
    );
    assert_eq!(
        group_target_order_by_id(
            &mut g0,
            &mut log,
            true,
            0,
            Some(0x77),
            GroupTargetKind::Targetable,
            0,
            STOP,
            2,
            1.0,
            2.0
        ),
        0
    );
    assert!(log.is_empty());
}

#[test]
fn name_forms_resolve_and_reject_unknown() {
    assert_eq!(resolve_order_id("move"), Some(MOVE));
    assert_eq!(resolve_order_id("attack"), Some(ATTA));
    assert_eq!(resolve_order_id("no-such-order"), None);
    let mut log = Vec::new();
    let mut g = Hooks::default();
    for name in [
        "no-such-order",
        "no-such-order-2",
        "no-such-order-3",
        "no-such-order-4",
    ] {
        assert_eq!(
            group_point_order(&mut g, &mut log, true, 12, 2, name, 2, 1.0, 2.0),
            0
        );
        assert_eq!(group_immediate_order(&mut g, &mut log, true, &[2], name), 0);
        assert_eq!(
            group_target_order(
                &mut g,
                &mut log,
                true,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                2,
                name,
                2,
                1.0,
                2.0
            ),
            0
        );
    }
    assert!(log.is_empty());
}
