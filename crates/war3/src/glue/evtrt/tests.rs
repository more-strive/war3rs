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
        tree_id: None,
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None,
        tree_id: None,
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
        tree_id: None,
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None,
        tree_id: None,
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
        tree_id: None,
        name: None,
        children: (0..1)
            .map(|_| DefNode {
                fdf_kind: Some("GLUETEXTBUTTON".into()),
                tree_id: None,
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

/// Options 设备族 case6 → 控件态 + 应用分发（E-0121④/E-0127）。
///
/// **2026-11-19 设置交互窗口径修正**：E-0121④ 的「写集」落在**控件态**
/// （`ok_values`）与运行期应用（`PrefApplied`），注册表/缓存落盘只由 OK
/// 写集触发——依据 Cancel=重读存储放弃修改（同档④）这一语义约束；若编辑
/// 即写缓存则 Cancel 无可恢复（详见 `optsedit` 未决②）。
#[test]
fn options_device_family_pref_write() {
    let mut rt = boot_menu_chain();
    let opt = rt.mgr.build_screen(3, Some(&options_defs())).unwrap();
    rt.register_screen(3, FrameId(opt)).unwrap();
    rt.ok_values.insert(0x1a, 1);
    rt.dispatch_case(3, 0x06, 0);
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::PrefApplied { id: 0x1a, .. })));
    // 编辑不落缓存（缓存=落盘镜像，OK 写集才推入）。
    assert_eq!(rt.prefs.cached_int(0x1a), None);
    // 走真实编辑入口：控件态写入 + ControlEdited 记账。
    assert!(rt.options_control_edit(0x06, OptionsControlValue::One(0)));
    assert_eq!(rt.ok_values.get(&0x1a).copied(), Some(0));
    assert!(rt.log.iter().any(|e| matches!(
        e,
        ActionEvent::ControlEdited {
            screen: 3,
            case: 0x06,
            id: 0x1a,
            value: 0
        }
    )));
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

/// Options SUSPEND 行（E-0121 raw 摘要 B 节【定】：case 0x10/0x14 共体 inline
/// 「SUSPEND|=1; return 1」）。
#[test]
fn options_suspend_rows() {
    let mut rt = boot_menu_chain();
    let opt = rt.mgr.build_screen(3, Some(&options_defs())).unwrap();
    rt.register_screen(3, FrameId(opt)).unwrap();
    for case in [0x10u32, 0x14] {
        let before = rt.log.len();
        rt.dispatch_case(3, case, 0);
        assert!(
            rt.log[before..]
                .iter()
                .any(|e| matches!(e, ActionEvent::SuspendSet)),
            "case {case:#x} → SUSPEND|=1"
        );
    }
    assert!(rt.mgr.suspend, "旗标位置位（E-0063 同址 0x6fb662e8）");
}

/// Options tab 三段切换序的 case 驱动闭环（E-0167② 相位即 slot3 case：
/// case0 前缀+武装 → case 0xf 隐旧+布防 0x12 → case 0x12 布防 0x11 →
/// case 0x11 显新+入场 tag0x10；E-0170① tag→槽3 &CKeyEvent{+8=tag}）。
#[test]
fn options_tab_phases_case_driven() {
    let mut rt = boot_menu_chain();
    let opt = rt.mgr.build_screen(3, Some(&options_defs())).unwrap();
    rt.register_screen(3, FrameId(opt)).unwrap();
    rt.dispatch_case(3, 0x00, 0); // tab 0 选择
    assert_eq!(rt.tab_seq.pending, Some(0));
    rt.dispatch_case(3, 0x0f, 0); // 淡出到位：隐旧+布防 0x12
    rt.dispatch_case(3, 0x12, 0); // 布防 0x11
    rt.dispatch_case(3, 0x11, 0); // 显新+入场
    assert_eq!(rt.tab_seq.current, Some(0), "三段序完成");
    assert!(rt
        .tab_seq
        .log
        .iter()
        .any(|e| matches!(e, OptionsTabEvent::NewPanelShown { tab: 0 })));
    // 相位事件不产生额外 Dispatched/Recorded 审计噪音以外的执行面（tab_seq
    // 承载），case 0x13（入场 id 0x16）等其他 case 仍走 Recorded 登记。
    let before = rt.log.len();
    rt.dispatch_case(3, 0x13, 0);
    assert!(rt.log[before..].iter().any(|e| matches!(
        e,
        ActionEvent::Recorded {
            screen: 3,
            case: 0x13,
            ..
        }
    )));
}

/// MainMenu case1 BN 连接初始化（E-0121 raw 摘要 A 节【定】：FUN_6f2c8120 内
/// SUSPEND|=1——已证执行面；串/注册链形状级沿留登记）。
#[test]
fn main_menu_case1_bn_init_suspend() {
    let mut rt = boot_menu_chain();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    let before = rt.log.len();
    rt.dispatch_case(2, 0x01, 0);
    assert!(rt.log[before..]
        .iter()
        .any(|e| matches!(e, ActionEvent::SuspendSet)));
    assert!(rt.log[before..].iter().any(
        |e| matches!(e, ActionEvent::Recorded { screen: 2, case: 0x01, handler_va, .. } if *handler_va == 0x6f2c_8120)
    ));
    assert!(rt.mgr.suspend);
}

/// 扩屏十屏 case 路由保真（E-0123/E-0125/E-0126/E-0118 case 表消费）：
/// 5..15 走 [`crate::glue::screenmgr::GlueMgr::route_case`]（`CaseRouted` 携
/// 表内 handler VA/summary/confidence）——**2026-11-19 菜单资源管线窗接线**：
/// 此前该域只落 `Recorded`，鼠标点击到 case 后无路由副作用。
/// 表外 case 仍落 `Recorded`（携真 handler VA，不冒充执行）。
#[test]
fn extended_cases_note_carries_table_semantics() {
    let mut rt = boot_menu_chain();
    // (屏, case, 期望 handler VA)——逐屏取已证代表行（VR/LS Cancel、SS 0xd
    // 哨兵、BN Main 0x19 退场路、Skirmish Cancel 族）。
    for (screen, case, want_va) in [
        (5u8, 12u32, cases::skirmish_case(12).unwrap().handler_va),
        (13, 1, crate::glue::cases::FN_CANCEL_SWITCH_VR),
        (14, 1, 0x6f2c_8cb0), // LS case1 handler（体内调 FUN_6f2e4290(4)）
        (12, 0x0d, crate::glue::cases::FN_SS_EXIT_ROUTE),
        (15, 0x19, cases::FN_SETSCREEN),
    ] {
        let before = rt.mgr.log.len();
        rt.dispatch_case(screen, case, 0);
        assert!(
            rt.mgr.log[before..].iter().any(|e| matches!(
                e,
                crate::glue::screenmgr::ScreenEvent::Ext(
                    crate::glue::screenmgr::ExtEvent::CaseRouted {
                        screen: s,
                        code: c,
                        handler_va,
                        ..
                    }
                ) if *s == screen && *c == case && *handler_va == want_va
            )),
            "屏 {screen} case {case:#x} 路由携真 handler {want_va:#x}"
        );
    }
    // 表外 case（同屏表无此行）→ Recorded 兜底（handler VA 走 cases_note）。
    let before = rt.log.len();
    rt.dispatch_case(5, 0x7f, 0);
    assert!(
        rt.log[before..].iter().any(|e| matches!(
            e,
            ActionEvent::Recorded {
                screen: 5,
                case: 0x7f,
                ..
            }
        )),
        "表外 case 落 Recorded（不冒充执行）"
    );
}

// ---------------------------------------------------------------------------
// D4 专项：全屏导航 e2e 扩展（2026-11-19 第 4 轮；纯消费零新 job——
// E-0122②③+E-0270③④（SP ViewReplay 链）、E-0114/E-0121 case0x1c
// （LAN kind1 延迟 8）、E-0277①（MM case8 观看最近回放门序））
// ---------------------------------------------------------------------------

fn sp_defs() -> DefNode {
    let frame = |name: &str| DefNode {
        fdf_kind: Some("GLUETEXTBUTTON".to_string()),
        tree_id: None,
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![frame("ViewReplayButton"), frame("CancelButton")],
    }
}

fn vr_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![DefNode {
            fdf_kind: Some("GLUETEXTBUTTON".to_string()),
            tree_id: None,
            name: Some("CancelButton".to_string()),
            children: vec![],
        }],
    }
}

fn lm_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![DefNode {
            fdf_kind: Some("GLUETEXTBUTTON".to_string()),
            tree_id: None,
            name: Some("CancelButton".to_string()),
            children: vec![],
        }],
    }
}

/// SP ViewReplay 全链（E-0122②+E-0270③④）：ViewReplayButton 点击→槽55
/// case2→模式选择 id=0xd（**点击只写目标域 +0x2c0**）→入场直达承载
/// case0x16 布防 tag 0x1a→pump 到期（tag 即 case 号）→case0x1a→
/// SetScreen([+0x2c0]=13 ViewReplayScreen)。0x15/0x16 分发触发序=运行期
/// 未证（E-0270 未决①）——e2e 以显式 dispatch_case(4,0x16) 承载入场直达
/// （FUN_6f2c8d60 布防站二），中间连锁不建模不猜。
#[test]
fn single_player_view_replay_full_chain() {
    let mut rt = boot_menu_chain();
    let sp = rt.mgr.build_screen(4, Some(&sp_defs())).unwrap();
    rt.register_screen(4, FrameId(sp)).unwrap();
    let vr = rt.mgr.build_screen(13, Some(&vr_defs())).unwrap();
    rt.register_screen(13, FrameId(vr)).unwrap();
    rt.mgr.set_screen(4, 0).unwrap();
    // 点击 → fire → 屏槽3 case2（named("ViewReplayButton",2)）。
    rt.click_control(4, "ViewReplayButton");
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::Dispatched { screen: 4, case: 2 })));
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::ModeSelected { id: 0xd })));
    // 只写目标域：+0x2c0=0xd（未切屏）。
    assert_eq!(
        rt.mgr
            .screen(4)
            .unwrap()
            .delayed_value(crate::glue::cases::MODE_ID_FIELD),
        Some(0xd)
    );
    assert_eq!(rt.mgr.current, Some(4), "点击不切屏（E-0270③）");
    // 入场直达承载：case0x16 布防 tag 0x1a（FUN_6f2c8d60；媒体时长=E-0306 SP Death 0.666s）。
    rt.set_timer_media_duration(4, cases::SP_EXIT_CASE, 0.666);
    rt.set_timer_clock(0.0);
    rt.dispatch_case(4, 0x16, 0);
    assert!(rt.log.iter().any(|e| matches!(
        e,
        ActionEvent::TimerArmed {
            screen: 4,
            tag: 0x1a,
            armed_duration,
            ..
        } if (*armed_duration - 0.666).abs() < 1e-6
    )));
    // 未到期不触发，推进墙钟至 deadline 到期泵：tag 即 case 号 → case0x1a → SetScreen(13)。
    assert_eq!(rt.pump_case_timers(0.5), 0);
    assert_eq!(rt.mgr.current, Some(4), "未到期停留 SP");
    assert_eq!(rt.pump_case_timers(0.7), 1);
    assert_eq!(rt.mgr.current, Some(13), "0x1a 到期 SetScreen(13)");
    assert!(rt.log.contains(&ActionEvent::ScreenSwitched {
        from: Some(4),
        to: 13,
    }));
}

/// MM case0x1c kind1（E-0114 LAN 面板事件通道后继 + E-0121 A 节）：注销
/// 〔形状级〕+kind==1→延迟切屏 +0x250=8 LocalMultiplayerJoin→case0x19
/// 消费点→SetScreen(8)。
#[test]
fn main_menu_lan_case1c_kind1_delayed_switch_to_lmjoin() {
    let mut rt = boot_menu_chain();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    let lm = rt.mgr.build_screen(8, Some(&lm_defs())).unwrap();
    rt.register_screen(8, FrameId(lm)).unwrap();
    rt.mgr.set_screen(2, 0).unwrap();
    rt.dispatch_case(2, 0x1c, 1);
    assert_eq!(
        rt.mgr
            .screen(2)
            .unwrap()
            .delayed_value(crate::glue::screenmgr::targets::DELAYED_FIELD_MAIN),
        Some(8)
    );
    assert_eq!(rt.mgr.current, Some(2), "kind1 只写延迟域");
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(8), "case0x19 消费 SetScreen(8)");
    assert!(rt.log.contains(&ActionEvent::ScreenSwitched {
        from: Some(2),
        to: 8,
    }));
}

/// MM case8 观看最近回放（E-0277① 定谳门序链 FUN_6f2da7f0）：门读数=
/// 显式输入 [`EventRuntime::watch_replay_gates`]——缺省（菜单相位无回放
/// 档挂接）→ReplayAbsent；门全开+版本对 {0x1b,0x17ab}→ConfirmChainBuilt。
#[test]
fn main_menu_case8_watch_last_replay_gates() {
    let mut rt = boot_menu_chain();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    rt.mgr.set_screen(2, 0).unwrap();
    // 缺省门（全关）→ 回放缺席支。
    rt.dispatch_case(2, 0x08, 0);
    assert!(rt.log.iter().any(|e| matches!(
        e,
        ActionEvent::WatchReplayRun {
            built_confirm: false
        }
    )));
    assert!(rt.log.iter().any(
        |e| matches!(e, ActionEvent::Recorded { screen: 2, case: 0x08, handler_va, .. }
            if *handler_va == crate::glue::qrmodal::FN_WATCH_LAST_REPLAY)
    ));
    // 门全开+版本对 → Confirm 模态建链（QR 族=模态创建，非 SetScreen）。
    rt.watch_replay_gates = crate::glue::qrmodal::WatchReplayGates {
        replay_present: true,
        session_gates: true,
        version: (0x1b, 0x17ab),
    };
    rt.dispatch_case(2, 0x08, 0);
    assert!(rt.log.iter().any(|e| matches!(
        e,
        ActionEvent::WatchReplayRun {
            built_confirm: true
        }
    )));
    assert_eq!(
        rt.mgr.current,
        Some(2),
        "模态创建族不经 SetScreen（E-0277①）"
    );
}

// ── BN init 两支接线（E-0273 事实④·R498·MENU-CSCREENS-W 续棒）──

/// ==-1 支（缺省 bn_gateway_index）＝缺省网关串构造形状级；SUSPEND 置位
/// 维持；会话生成不发生（LanSessionGen 零行）。
#[test]
fn bn_init_default_gateway_branch() {
    let mut rt = boot_menu_chain();
    assert_eq!(rt.bn_gateway_index, -1, "缺省 -1＝菜单相位无网关档案承载");
    rt.dispatch_case(2, 0x01, 0);
    assert!(rt.log.iter().any(|e| matches!(e, ActionEvent::SuspendSet)));
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::Recorded {
                screen: 2,
                case: 0x01,
                ..
            }
        )),
        "==-1 支 Recorded 应记录"
    );
    assert!(
        !rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::LanSessionGen { .. })),
        "==-1 支不触发会话生成"
    );
}

/// ConnectInit 支（bn_gateway_index=0）：失败门（缺省 Failed）→会话生成
/// FailedDelivered→投递 {5}→case 0x15 派发＋对话框栈 push＋SUSPEND 置位。
#[test]
fn bn_init_connect_init_failed_delivery() {
    let mut rt = boot_menu_chain();
    rt.bn_gateway_index = 0;
    rt.dispatch_case(2, 0x01, 0);
    assert!(
        rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::LanSessionGen { attached: false })),
        "会话生成行应记录（attached=false）"
    );
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::NetEventDelivered {
                screen: 2,
                case: 0x15,
                kind: 5
            }
        )),
        "失败投递 {{5}}→case 0x15 应记录"
    );
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::Dispatched {
                screen: 2,
                case: 0x15
            }
        )),
        "case 0x15 派发应记录"
    );
    assert!(rt.log.iter().any(|e| matches!(e, ActionEvent::SuspendSet)));
    assert!(
        rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::DialogStackPushed { screen: 2, .. })),
        "对话框栈 push 应记录"
    );
}

/// ConnectInit 支挂接门（lan_gate=Attached）→会话生成驻留（attached=true）；
/// 零失败投递（Attached 支无投递）；SUSPEND/栈 push 同发生。
#[test]
fn bn_init_connect_init_attached() {
    use crate::glue::lansession::LanGate;
    let mut rt = boot_menu_chain();
    rt.bn_gateway_index = 3;
    rt.lan_gate = LanGate::Attached;
    rt.dispatch_case(2, 0x01, 0);
    assert!(
        rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::LanSessionGen { attached: true })),
        "挂接支会话生成应记录"
    );
    assert!(
        !rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::NetEventDelivered { .. })),
        "Attached 支零失败投递"
    );
    assert!(
        rt.lan_session.generated && rt.lan_session.attached.is_some(),
        "会话生成驻留态应写入"
    );
    assert!(rt.log.iter().any(|e| matches!(e, ActionEvent::SuspendSet)));
}
