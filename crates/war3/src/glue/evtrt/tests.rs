use super::*;
use crate::fdf::cframe::DefNode;

fn boot_menu_chain() -> EventRuntime {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    rt
}

fn mm_defs() -> DefNode {
    let frame = |name: &str, kind: &str| DefNode {
        fdf_kind: Some(kind.to_string()),
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None,
        name: None,
        children: [
            ("SinglePlayerButton", "GLUETEXTBUTTON"),
            ("BattleNetButton", "GLUETEXTBUTTON"),
            ("OptionsButton", "GLUETEXTBUTTON"),
        ]
        .iter()
        .map(|(n, k)| frame(n, k))
        .collect(),
    }
}

fn options_defs() -> DefNode {
    let frame = |name: &str, kind: &str| DefNode {
        fdf_kind: Some(kind.to_string()),
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None,
        name: None,
        children: [
            ("GameplayButton", "GLUETEXTBUTTON"),
            ("VideoButton", "GLUETEXTBUTTON"),
            ("SoundButton", "GLUETEXTBUTTON"),
            ("OKButton", "GLUETEXTBUTTON"),
            ("CancelButton", "GLUETEXTBUTTON"),
        ]
        .iter()
        .map(|(n, k)| frame(n, k))
        .collect(),
    }
}

/// 注册对装载（E-0101 三步链）：Named 8+Direct 1 → control_set 3 节点
/// （合成树只含 3 名，其余 NameMiss 如实登记）+ Direct 表 1 载荷。
#[test]
fn register_main_menu_three_step_chain() {
    let mut rt = boot_menu_chain();
    let frame = rt.mgr.build_screen(2, Some(&mm_defs())).expect("MM 构建");
    rt.register_screen(2, FrameId(frame as u32)).expect("装载");
    let s = rt.screens[2].as_ref().unwrap();
    // 三步链产物：3 Named 命中（合成树）+5 NameMiss + Direct 1。
    assert_eq!(s.control_set.len(), 3);
    assert_eq!(
        rt.log
            .iter()
            .filter(|e| matches!(e, ActionEvent::NameMissed { .. }))
            .count(),
        5
    );
    assert_eq!(s.direct.len(), 1);
    assert_eq!(s.direct[0].events, vec![2]);
    // 观察者表：桶键=类别键 0x40090064、载荷=事件号（E-0101 事实②）。
    let sp = s.node("SinglePlayerButton").unwrap();
    assert_eq!(sp.events, vec![0]);
    assert_eq!(sp.observer.count, 1);
    assert_eq!(
        sp.observer.buckets[sp.observer.bucket_index(targets::KEY_CONTROL)][0].value,
        0
    );
    assert_eq!(
        sp.observer.buckets[sp.observer.bucket_index(targets::KEY_CONTROL)][0].key,
        targets::KEY_CONTROL
    );
    // 三步②：控件 +4 计数++（集挂）。
    let sp_frame = sp.frame;
    assert_eq!(
        rt.mgr.arena.body(sp_frame).refcount,
        3,
        "树挂1+槽55字段域挂1（MAIN_MENU_TABLE +0x224）+CControlSet集挂1"
    );
    // handler（屏）引用计数：3 Named 命中 + 1 Direct（表写入序内各 ++）。
    assert_eq!(rt.handlers.counts.get(&2), Some(&4));
}

/// 点击全链：SinglePlayerButton（事件0）→ 槽7 激活 → fire → 屏槽3 case0
/// → 延迟写 4 → case0x19 消费 → SetScreen(4)（E-0101④/E-0102⑤/E-0114）。
#[test]
fn click_to_screen_switch_full_chain() {
    let mut rt = boot_menu_chain();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    let sp_defs = DefNode {
        fdf_kind: None,
        name: None,
        children: (0..1)
            .map(|_| DefNode {
                fdf_kind: Some("GLUETEXTBUTTON".into()),
                name: Some("SkirmishButton".into()),
                children: vec![],
            })
            .collect(),
    };
    let sp = rt.mgr.build_screen(4, Some(&sp_defs)).unwrap();
    rt.register_screen(4, FrameId(sp)).unwrap();
    rt.mgr.set_screen(2, 0).unwrap();
    rt.click_control(2, "SinglePlayerButton");
    // 槽7 激活双侧通知（全局写+激活通知；首激活无旧失活）。
    assert!(rt.log.contains(&ActionEvent::Activated(
        evtchain::ActivationCall::GlobalSwitch {
            control: rt.active.current.unwrap(),
        }
    )));
    // fire 全序（守卫开/计数/走查/计数回落）。
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::Fired(evtchain::FireCall::Gate(true)))));
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::Dispatched { screen: 2, case: 0 })));
    // 延迟写 4 → 消费 → 切屏 4。
    assert_eq!(
        rt.mgr
            .screen(2)
            .unwrap()
            .delayed_value(crate::glue::screenmgr::targets::DELAYED_FIELD_MAIN),
        Some(4)
    );
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(4));
    assert!(rt.log.contains(&ActionEvent::ScreenSwitched {
        from: Some(2),
        to: 4,
    }));
}

/// OptionsButton（事件4）→ case4 → 延迟 3 → Options OK/Cancel 反转闭环
/// （E-0120②/E-0121④ + E-0127 应用分发）。
#[test]
fn options_ok_cancel_inversion() {
    let mut rt = boot_menu_chain();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    let opt = rt.mgr.build_screen(3, Some(&options_defs())).unwrap();
    rt.register_screen(3, FrameId(opt)).unwrap();
    rt.mgr.set_screen(2, 0).unwrap();
    // 主菜单 → Options。
    rt.click_control(2, "OptionsButton");
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(3));
    // OK：写集 8 项（控件态给齐）→ 写+应用分发 → 音频形状 → 清 SUSPEND
    // → +0x180=2 → case0x16 消费 → SetScreen(2)。
    for (id, v) in [
        (0x1a, 1),
        (0x1b, 80),
        (0x1c, 1),
        (0x1d, 70),
        (0x1e, 0),
        (5, 30),
        (9, 1),
        (10, 0),
    ] {
        rt.ok_values.insert(id, v);
    }
    rt.mgr.set_suspend();
    rt.click_control(3, "OKButton");
    assert_eq!(rt.prefs.cached_int(0x1a), Some(1));
    assert_eq!(rt.prefs.cached_int(0x1b), Some(80));
    assert!(rt.log.iter().any(
        |e| matches!(e, ActionEvent::AudioCall { va, .. } if *va == targets::OPTIONS_OK_AUDIO)
    ));
    assert!(!rt.mgr.suspend, "OK 清 SUSPEND");
    assert_eq!(
        rt.mgr
            .screen(3)
            .unwrap()
            .delayed_value(crate::glue::screenmgr::targets::DELAYED_FIELD_OPTIONS),
        Some(2)
    );
    rt.dispatch_case(3, 0x16, 0);
    assert_eq!(rt.mgr.current, Some(2), "OK→MainMenu 切回");
    // Cancel：回滚集 14 项比较读+条件重读（写值≠存储才重读）。
    rt.ok_values.insert(0x1a, 0); // 控件态翻转
    rt.click_control(3, "CancelButton");
    // 存储值 1 ≠ 控件态 0 → 重读应用。
    assert!(rt.log.contains(&ActionEvent::RollbackRead {
        id: 0x1a,
        stored: 1,
        reapplied: true,
    }));
    assert_eq!(
        rt.prefs.cached_int(0x1a),
        Some(1),
        "存储偏好不被 Cancel 改写"
    );
    assert!(rt.log.contains(&ActionEvent::UiRefreshed));
}

/// Options 设备族 case6 → 写偏好 0x1a+应用分发（E-0121④/E-0127）。
#[test]
fn options_device_family_pref_write() {
    let mut rt = boot_menu_chain();
    let opt = rt.mgr.build_screen(3, Some(&options_defs())).unwrap();
    rt.register_screen(3, FrameId(opt)).unwrap();
    rt.ok_values.insert(0x1a, 1);
    rt.dispatch_case(3, 0x06, 0);
    assert_eq!(rt.prefs.cached_int(0x1a), Some(1));
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::PrefApplied { id: 0x1a, .. })));
}

/// Title case1 → SetScreen(2)（E-0126⑩/E-0063 常量点）。
#[test]
fn title_case1_switches_to_main_menu() {
    let mut rt = boot_menu_chain();
    let t = rt.mgr.build_screen(0, None).unwrap();
    rt.register_screen(0, FrameId(t)).unwrap();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    rt.dispatch_case(0, 1, 0);
    assert_eq!(rt.mgr.current, Some(2));
    assert!(rt
        .log
        .contains(&ActionEvent::ScreenSwitched { from: None, to: 2 }));
}

/// 重复装载拒绝 + 未知屏显式错。
#[test]
fn registration_errors() {
    let mut rt = boot_menu_chain();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    assert_eq!(
        rt.register_screen(2, FrameId(mm)),
        Err(RegError::AlreadyLoaded(2))
    );
    assert_eq!(
        rt.register_screen(30, FrameId(mm)),
        Err(RegError::UnknownScreen(30))
    );
}

/// 首批四屏注册⊆case 不变式（E-0102 核心断言产品面复现）。
#[test]
fn registered_subset_of_cases_first_batch() {
    for i in [0usize, 2, 3, 4] {
        assert!(
            matches!(
                events::registered_subset_of_cases(i),
                events::SubsetCheck::Subset | events::SubsetCheck::NoCaseTable
            ),
            "屏 {i} 注册⊆case"
        );
    }
}
