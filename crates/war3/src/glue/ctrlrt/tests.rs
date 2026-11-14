use super::*;

fn ctrl(class: &str) -> Control {
    let contract = Control::by_class(class).expect("家族契约在册");
    Control::new(contract)
}

/// 域A/域B 四原语对：set 形 `cur|sticky|p`、clear 形 `(~p&cur)|sticky`、
/// 粘滞位不可经 clear 摘除（E-0169 ①；粘滞字段写方=未决①沿留，测试
/// 以直置粘滞字承载场景）。
#[test]
fn domain_primitives_and_sticky() {
    let mut s = DomainState::default();
    assert!(s.set_a(0x10));
    assert_eq!(s.a_cur, 0x10);
    assert!(!s.set_a(0x10), "同位再 set 无变化");
    // clear 未粘滞位生效。
    assert!(s.set_a(0x20));
    assert!(s.clear_a(0x20));
    assert!(!s.test_a(0x20));
    assert!(s.test_a(0x10));
    // 粘滞场景：sticky 置位后 clear 不可摘除（写方未证，直置承载）。
    s.a_sticky = 0x40;
    s.a_cur = 0;
    s.clear_a(0x40);
    assert_eq!(
        s.a_cur, 0x40,
        "粘滞位 OR 回：clear 不摘除（cur 回弹到 sticky）"
    );
    assert_eq!(s.clear_a(0x40), false, "已回弹态再 clear 无变化");
    // 域B 同形（尾跳目标 vt[61] 不同，模型同态承载）。
    assert!(s.set_b(8));
    assert!(s.test_b(8));
    assert!(s.clear_b(8));
    s.b_sticky = 8;
    s.clear_b(8);
    assert_eq!(s.b_cur, 8, "域B 粘滞位 OR 回");
    assert_eq!(s.clear_b(8), false, "已回弹态再 clear 无变化");
}

/// 按下/抬起序列（FUN_6f0bec20/6f0bedf0 + 按下获焦 bit1）。
#[test]
fn press_release_sequence() {
    let mut c = ctrl("CGlueButtonWar3");
    let out = press(&mut c);
    assert!(out.contains(&CtrlEvent::Pressed));
    assert!(c.state.test_a(domain_a::PRESSED));
    assert!(c.state.test_a(domain_a::ACTIVE), "按下获焦 bit1 set");
    let out = release(&mut c);
    assert!(out.contains(&CtrlEvent::Released));
    assert!(!c.state.test_a(domain_a::PRESSED));
    assert!(
        c.state.test_a(domain_a::ACTIVE),
        "激活显示态保持（失活体另路 clear）"
    );
}

/// MouseEnter/Leave + fire 载荷（FUN_6f0beac0/6f0beb10）。
#[test]
fn mouse_hover_events() {
    let mut c = ctrl("CGlueTextButtonWar3");
    let out = mouse_enter(&mut c);
    assert_eq!(
        out,
        vec![
            CtrlEvent::DomainASet {
                mask: 0x10,
                changed: true
            },
            CtrlEvent::MouseEnter { fired_payload: 1 },
        ]
    );
    let out = mouse_leave(&mut c);
    assert!(matches!(
        out.last(),
        Some(CtrlEvent::MouseLeave { fired_payload: 0 })
    ));
    assert!(!c.state.test_a(domain_a::HOVER));
}

/// SetVisible（FUN_6f095350：谓词→set/clear 域A 0x20）。
#[test]
fn visible_bit() {
    let mut c = ctrl("CGlueCheckBoxWar3");
    assert!(set_visible(&mut c, true)
        .iter()
        .any(|e| matches!(e, CtrlEvent::VisibleSet { visible: true })));
    assert!(c.state.test_a(domain_a::VISIBLE));
    set_visible(&mut c, false);
    assert!(!c.state.test_a(domain_a::VISIBLE));
}

/// 槽60：家族 delta 位测试（TextButton&4/EditBox&0x40/基体&1）+
/// 0x40090068 fire + 尾跳槽66。
#[test]
fn slot60_family_masks_and_fire() {
    // TextButton：delta=1（基体位）不触发家族槽60 覆写位测试（&4 未中）。
    let mut tb = ctrl("CGlueTextButtonWar3");
    assert!(slot60_notify(&mut tb, 1, true).is_empty());
    // delta=4 命中 → fire + 槽66。
    let out = slot60_notify(&mut tb, 4, true);
    assert!(out.contains(&CtrlEvent::Slot60FocusDelta { delta: 4 }));
    assert!(out.contains(&CtrlEvent::Slot60Fired { key: 0x40090068 }));
    // EditBox delta&0x40。
    let mut eb = ctrl("CGlueEditBoxWar3");
    assert!(slot60_notify(&mut eb, 1, true).is_empty());
    assert!(
        slot60_notify(&mut eb, 0x40, false).contains(&CtrlEvent::Slot60FocusDelta { delta: 0x40 })
    );
    // 观察者查询未命中 → 不 fire（FUN_6f0566d0 查询形）。
    let mut b = ctrl("CGlueButtonWar3");
    assert!(!slot60_notify(&mut b, 1, false)
        .iter()
        .any(|e| matches!(e, CtrlEvent::Slot60Fired { .. })));
}

/// 槽66 家族反应面（E-0169 ⑤ 位测试表：Button 域A{1,2,4,0x10}+域B{0x200}）。
#[test]
fn slot66_family_reactions() {
    let mut b = ctrl("CGlueButtonWar3");
    let out = slot66_notify(&mut b, 0x200);
    assert!(out.contains(&CtrlEvent::Slot66React {
        domain_a: 0,
        domain_b: 0x200,
    }));
    // 基体三路（域B 0x10/0x40/0x20）走 evtchain::propagate。
    let mut base = ctrl("CGlueCheckBoxWar3");
    let out = slot66_notify(&mut base, 0x20);
    assert!(out.iter().any(|e| matches!(
        e,
        CtrlEvent::Slot66Propagate(evtchain::VisibilityPropagation::UnloadRefs)
    )));
}

/// 槽67 焦点位传播器极性（param≠0→set/param=0→clear；E-0169 ⑤ 定案）
/// 与装载器 vt+0x10c(enable) 同槽形状（E-0166 使能/禁用）。
#[test]
fn slot67_polarity() {
    let mut c = ctrl("CGlueButtonWar3");
    let out = slot67_focus(&mut c, 1);
    assert!(out.contains(&CtrlEvent::Slot67Focus {
        param: 1,
        set: true
    }));
    assert!(c.state.test_a(domain_a::FOCUS));
    let out = slot67_focus(&mut c, 0);
    assert!(out.contains(&CtrlEvent::Slot67Focus {
        param: 0,
        set: false
    }));
    assert!(!c.state.test_a(domain_a::FOCUS));
}

/// 槽3 点击分发（键族+param 门 → 槽59 音效 → Button 状态写）。
#[test]
fn click_dispatch_keys_and_sound() {
    let mut b = ctrl("CGlueButtonWar3");
    let out = click(&mut b, targets::CLICK_KEY_SELF, 0x20);
    assert_eq!(
        out,
        vec![
            CtrlEvent::ClickSound {
                va: targets::CLICK_SOUND
            },
            CtrlEvent::ClickStateWrite,
        ]
    );
    // param 不在 {0x20,0x201} → 不命中。
    assert!(click(&mut b, targets::CLICK_KEY_SELF, 0x99).is_empty());
    // CheckBox 复选音。
    let mut cb = ctrl("CGlueCheckBoxWar3");
    assert_eq!(
        click(&mut cb, targets::CLICK_KEY_SELF, 0x201),
        vec![CtrlEvent::ClickSound {
            va: targets::CHECK_SOUND
        }]
    );
    // 激活族键 0x40090069（Button/CheckBox 契约键族在册）。
    assert!(!click(&mut b, targets::CLICK_KEY_ACTIVATE, 0).is_empty());
    // 键不在契约族 → 空。
    assert!(click(&mut b, 0x1234_5678, 0x20).is_empty());
}

/// tooltip 形状面（槽34/35；串字段偏移按契约）。
#[test]
fn tooltip_contract_shape() {
    let b = ctrl("CGlueButtonWar3");
    assert_eq!(
        tooltip_toggle(&b, true),
        vec![CtrlEvent::TooltipToggle {
            start: true,
            str_off: Some(0x1e4),
        }]
    );
    // ToolTip/SGF 无 tooltip 串字段（None 不猜）。
    let tt = ctrl("CGlueToolTipWar3");
    assert_eq!(
        tooltip_toggle(&tt, false),
        vec![CtrlEvent::TooltipToggle {
            start: false,
            str_off: None,
        }]
    );
}
