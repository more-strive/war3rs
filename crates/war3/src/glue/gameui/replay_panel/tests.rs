//! replay_panel 模型层纯函数向量（lib 内建测·E-0273 MAPLIST10/11 期望值；
//! 2026-12-20 R516 MENU-REPLAYPANEL-W）。

use crate::glue::gameui::replay_panel as rp;

/// `dispatch_index`：跳表下标界检（含 0xe0063 下溢支·u32 wrapping）。
#[test]
fn dispatch_index_bounds() {
    assert_eq!(rp::dispatch_index(rp::EV_PAUSE), Some(0));
    assert_eq!(rp::dispatch_index(rp::EV_SPEED_UP), Some(1));
    assert_eq!(rp::dispatch_index(rp::EV_RESTART), Some(3));
    // 0xe0068＝跳表 idx4＝default 无动作臂（不是越界——越界才是 default 路径）。
    assert_eq!(rp::dispatch_index(rp::EV_UNUSED), Some(4));
    assert_eq!(rp::dispatch_index(rp::EV_CAMERA_CHECKBOX), Some(8));
    // 下溢/越界＝default 支（派发段 (unsigned)idx>8 → default）。
    assert_eq!(rp::dispatch_index(rp::EV_PAUSE - 1), None);
    assert_eq!(rp::dispatch_index(rp::EV_CAMERA_CHECKBOX + 1), None);
    assert_eq!(rp::dispatch_index(0xe0068 + 0x100), None);
}

/// `observer_route`：CGameUI 缺席→None；九臂 kind 对表。
#[test]
fn observer_route_table() {
    assert_eq!(rp::observer_route(rp::EV_PAUSE, false), None);
    let kinds = [
        (rp::EV_PAUSE, rp::ArmKind::Pause),
        (rp::EV_SPEED_UP, rp::ArmKind::SpeedUp),
        (rp::EV_SPEED_DOWN, rp::ArmKind::SpeedDown),
        (rp::EV_RESTART, rp::ArmKind::Restart),
        (rp::EV_UNUSED, rp::ArmKind::Default),
        (rp::EV_VISION_MENU, rp::ArmKind::VisionMenu),
        (rp::EV_FOG_CHECKBOX, rp::ArmKind::FogToggle),
        (rp::EV_TICK, rp::ArmKind::Tick),
        (rp::EV_CAMERA_CHECKBOX, rp::ArmKind::CameraToggle),
    ];
    for (ev, kind) in kinds {
        assert_eq!(rp::observer_route(ev, true), Some(kind), "event {ev:#x}");
    }
    // 臂表事件码与常量族逐位对合。
    for (idx, arm) in rp::OBSERVER_ARMS.iter().enumerate() {
        assert_eq!(rp::dispatch_index(arm.event), Some(idx));
    }
    assert_eq!(rp::OBSERVER_ARMS[4].callee, 0, "default 臂零 callee");
    assert_eq!(rp::OBSERVER_ARMS[1].inner_event, Some(0xa0084));
    assert_eq!(rp::OBSERVER_ARMS[2].inner_event, Some(0xa0085));
}

/// `tick_hms`：引擎序（秒=(t×0.001f+0.5f) 取整→H/M/S）非边界向量。
#[test]
fn tick_hms_engine_order() {
    assert_eq!(rp::tick_hms(0), (0, 0, 0));
    // 500ms→0.5f+0.5=1.0→1s；499ms→0.999→0s（+0.5 取整语义）。
    assert_eq!(rp::tick_hms(500), (0, 0, 1));
    assert_eq!(rp::tick_hms(499), (0, 0, 0));
    // 59999ms→59.999+0.5→60s→(0,1,0)。
    assert_eq!(rp::tick_hms(59_999), (0, 1, 0));
    // 3599999ms→3599.9995+0.5→3600s→(1,0,0)。
    assert_eq!(rp::tick_hms(3_599_999), (1, 0, 0));
    assert_eq!(rp::tick_hms(3_600_000), (1, 0, 0));
}

/// `speed_label`：den==1→'{num}X'／否则'{num}/{den}X'（Storm!#578 格式序）。
#[test]
fn speed_label_formats() {
    assert_eq!(rp::speed_label(2, 1), "2X");
    assert_eq!(rp::speed_label(1, 1), "1X");
    assert_eq!(rp::speed_label(2, 3), "2/3X");
    assert_eq!(rp::speed_label(0, 16), "0/16X");
}

/// 装配计划：查得全建（互斥勾选框置态 ebx/!ebx）；未查得＝空计划返 0。
#[test]
fn build_plan_outcome_and_mutex_checkboxes() {
    assert!(!rp::build_outcome(false));
    assert!(rp::build_outcome(true));
    assert!(
        rp::build_plan(false, true).is_empty(),
        "未查得＝返 0 支空计划"
    );
    let plan = rp::build_plan(true, true);
    assert_eq!(plan.len(), 9);
    assert_eq!(plan[0], rp::BuildStep::StatusbarLookup);
    assert_eq!(
        plan[7],
        rp::BuildStep::Checkboxes {
            fog_state: true,
            camera_state: false
        }
    );
    let plan2 = rp::build_plan(true, false);
    assert_eq!(
        plan2[7],
        rp::BuildStep::Checkboxes {
            fog_state: false,
            camera_state: true
        },
        "互斥勾选框初态 ebx/!ebx"
    );
}

/// 布点纯函数：x=k×0.0346f·y=0.003f（右锚并列）。
#[test]
fn button_pos_stride() {
    let (x0, y) = rp::button_pos(0);
    assert_eq!(x0.to_bits(), 0f32.to_bits());
    assert_eq!(y.to_bits(), rp::BUTTON_BASE_Y.to_bits());
    let (x3, _) = rp::button_pos(3);
    assert_eq!(x3.to_bits(), (3f32 * rp::BUTTON_STRIDE_X).to_bits());
    // 常量位型（0.032f/0.0346f/0.003f——摘要布点体行）。
    assert_eq!(rp::BUTTON_SIZE.to_bits(), 0.032f32.to_bits());
    assert_eq!(rp::BUTTON_STRIDE_X.to_bits(), 0.0346f32.to_bits());
    assert_eq!(rp::BUTTON_BASE_Y.to_bits(), 0.003f32.to_bits());
}

/// 分态贴图三定理分支。
#[test]
fn state_texture_three_branches() {
    assert_eq!(
        rp::state_texture_plan(true, false),
        rp::StateTextureOutcome::Direct
    );
    assert_eq!(
        rp::state_texture_plan(false, false),
        rp::StateTextureOutcome::NameMissTearDown
    );
    assert_eq!(
        rp::state_texture_plan(false, true),
        rp::StateTextureOutcome::LazyBuild
    );
    assert_eq!(rp::SIMPLE_TEXTURE_CTOR_ARGS, (0, 2, 1));
}

/// 在局门承载与八段守恒。
#[test]
fn gate_and_segment_conservation() {
    assert!(rp::creation_gate_open(true));
    assert!(!rp::creation_gate_open(false));
    let total: usize = rp::SEG_PLAN.iter().map(|(_, _, n)| n).sum();
    assert_eq!(total, 329, "八段条数守恒");
    // # 号连续：SEG[i+1] 起＝SEG[i] 止＋1。
    for w in rp::SEG_PLAN.windows(2) {
        assert_eq!(w[1].0, w[0].1 + 1, "段界连续 {}→{}", w[0].1, w[1].0);
    }
    assert_eq!(rp::SEG_PLAN[0].0, 0);
    assert_eq!(rp::SEG_PLAN[7].1, 328);
}

/// 单源 join：注册表工厂 VA＝FACTORY_WRAPPER；钮表事件码/字段偏移连续。
#[test]
fn registry_and_button_spec_joins() {
    assert_eq!(rp::registry_factory_join(), Some(rp::FACTORY_WRAPPER));
    for (idx, spec) in rp::BUTTON_SPECS.iter().enumerate() {
        assert_eq!(spec.event, 0xe0064 + idx as u32);
        assert_eq!(spec.field_off, 0x134 + 4 * idx as u32);
    }
    assert_eq!(rp::SUBSTANTIVE_OVERRIDES.len(), 11);
    assert_eq!(rp::TRIVIAL_OVERRIDES.len(), 3);
    assert_eq!(
        rp::OVERRIDE_CLASSES,
        rp::SUBSTANTIVE_OVERRIDES.len() + rp::TRIVIAL_OVERRIDES.len() + 5,
        "19 类＝实质 11＋平凡 3＋Icon 族 5 同体类名"
    );
}
