//! Campaign 屏 7 战役表/解锁位/难度回写与 SP 闭包单测（2026-12-11 第三轮拆分班自根文件外移；
//! `super::` 仍指 `campaign` 模块，语义不变）。

use std::path::Path;

use crate::menuflow::assemble::assemble;
use crate::menuflow::mouse::feed_wheel;
use crate::menuflow::{MenuConfig, PrefsStoreKind};

#[test]
fn menuflow_assemble_wires_campaign_rt_and_feed_wheel() {
    let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testdata")
        .join("WarcraftIIIFrozenThrone");
    if !gamedir.join("Game.dll").is_file() {
        return;
    }
    let cfg = MenuConfig {
        datadir: Some(gamedir.to_string_lossy().into_owned()),
        headless: true,
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut m = assemble(&cfg).expect("assemble menu");
    let crt = m.campaign_rt.as_ref().expect("campaign_rt assembled");
    assert_eq!(crt.catalog.campaigns.len(), 4);
    assert_eq!(
        crt.active_background_model.as_deref(),
        Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl")
    );

    // 屏 5 注入 30 项后经 feed_wheel 下滚 1 步
    m.rt.mgr.current = Some(5);
    if let Some(ml) = m.map_list.as_mut() {
        ml.set_scan(Box::new(|_| {
            Ok((0..30).map(|i| (format!("M{i:02}.w3x"), false)).collect())
        }));
        ml.browser.load_dir(r"Maps\Test", &*ml.scan);
        ml.loaded = true;
    }
    feed_wheel(&mut m, 400, -120);
    assert_eq!(m.map_list.as_ref().unwrap().first_visible, 1);
}

#[test]
fn menuflow_custom_campaign_ok_enters_screen7_and_cancel_forks() {
    let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testdata")
        .join("WarcraftIIIFrozenThrone");
    if !gamedir.join("Game.dll").is_file() {
        return;
    }
    let cfg = MenuConfig {
        datadir: Some(gamedir.to_string_lossy().into_owned()),
        headless: true,
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(6),
        ..Default::default()
    };
    let mut m = assemble(&cfg).expect("assemble screen 6");
    assert_eq!(m.rt.mgr.current, Some(6));

    // 1) 空选点 OK → 留屏 6，弹 NETERROR_NOCAMPAIGNSELECTED
    if let Some(cc) = m.custom_campaign_list.as_mut() {
        cc.set_scan(Box::new(|_| Ok(Vec::new())));
        cc.load_from_root();
    }
    let mark = m.batch_mark();
    m.rt.dispatch_case(6, 0, 1);
    m.pump_batch(Some(6), mark);
    assert_eq!(m.rt.mgr.current, Some(6));
    assert_eq!(
        m.campaign_rt.as_ref().and_then(|c| c.last_error_key),
        Some(crate::glue::campaign::NETERROR_NOCAMPAIGNSELECTED_KEY)
    );
    assert!(m.dialog_visible());
    let _ = m.rt.mgr.close_war3_dialog(1, 0);

    // 2) 选中合成 .w3n（3 按钮：btn0 可见，btn1 预解锁，btn2 锁定）点 OK → 屏 7
    let mut w3f_raw = Vec::new();
    w3f_raw.extend_from_slice(&1u32.to_le_bytes());
    w3f_raw.extend_from_slice(&9u32.to_le_bytes());
    w3f_raw.extend_from_slice(&6059u32.to_le_bytes());
    w3f_raw.extend_from_slice(b"Exodus of the Horde\0Normal\0Blizzard\0Desc\0");
    w3f_raw.extend_from_slice(&1u32.to_le_bytes());
    w3f_raw.extend_from_slice(&0i32.to_le_bytes());
    w3f_raw.extend_from_slice(b"CustomBg.mdx\0\0");
    w3f_raw.extend_from_slice(&0i32.to_le_bytes());
    w3f_raw.extend_from_slice(b"\0");
    w3f_raw.extend_from_slice(&0i32.to_le_bytes());
    w3f_raw.extend_from_slice(&0.0f32.to_le_bytes());
    w3f_raw.extend_from_slice(&1000.0f32.to_le_bytes());
    w3f_raw.extend_from_slice(&0.1f32.to_le_bytes());
    w3f_raw.extend_from_slice(&0u32.to_le_bytes());
    w3f_raw.extend_from_slice(&0i32.to_le_bytes());
    w3f_raw.extend_from_slice(&3i32.to_le_bytes());
    w3f_raw.extend_from_slice(&1u32.to_le_bytes());
    w3f_raw.extend_from_slice(b"Prologue\0Chasing Visions\0Orc01.w3x\0");
    w3f_raw.extend_from_slice(&0u32.to_le_bytes());
    w3f_raw.extend_from_slice(b"Chapter One\0Departures\0Orc02.w3x\0");
    w3f_raw.extend_from_slice(&0u32.to_le_bytes());
    w3f_raw.extend_from_slice(b"Chapter Two\0Locked\0Orc03.w3x\0");
    w3f_raw.extend_from_slice(&0i32.to_le_bytes());

    if let Some(crt) = m.campaign_rt.as_mut() {
        let key = crate::glue::campaign::custom_campaign_progress_key(
            &crt.progress.player_name,
            "Campaigns\\Demo.w3n",
        );
        let mut pe = crate::glue::campaign::CustomCampaignProgressEntry::default();
        pe.set_button_unlocked(1, true);
        crt.custom_progress.insert(key, pe);
    }
    if let Some(cc) = m.custom_campaign_list.as_mut() {
        cc.set_scan(Box::new(|_| Ok(vec![("Demo.w3n".to_string(), false)])));
        cc.set_w3f_loader(Box::new(move |_| Some(w3f_raw.clone())));
        cc.load_from_root();
        let _ = cc.browser.select_row(0, &mut m.rt.prefs);
        cc.on_selection_changed(100);
    }
    let mark2 = m.batch_mark();
    m.rt.dispatch_case(6, 0, 1);
    m.pump_batch(Some(6), mark2);
    assert_eq!(m.rt.mgr.current, Some(7));
    assert_eq!(
        m.rt.mgr.custom_campaign_sentinel,
        Some(crate::glue::campaign::CUSTOM_CAMPAIGN_SENTINEL)
    );
    let crt = m.campaign_rt.as_ref().expect("campaign_rt");
    assert_eq!(crt.current_name, "Exodus of the Horde");
    assert!(crt.current_header.is_empty());
    assert!(crt.mission_select_visible);
    assert_eq!(crt.current_items.len(), 2);

    // 3) 屏 7 Cancel (case 0x15)：自定义战役返屏 6；清空后官方战役返屏 4
    m.rt.mgr.route_case(7, 0x15).expect("cancel custom");
    assert_eq!(m.rt.mgr.current, Some(6));
    m.rt.mgr.switch_screen(7).expect("to screen 7");
    m.rt.mgr.clear_custom_campaign_path();
    m.rt.mgr.route_case(7, 0x15).expect("cancel official");
    assert_eq!(m.rt.mgr.current, Some(4));
}

// ── case 0x13 非返回场景装载分派（E-0191 C-CAMP013-1，2026-12-10 本窗）──

use super::CampaignRuntimeState;
use crate::glue::evtrt::{ActionEvent, CampaignScenarioBranch, CampaignScenarioPending};

/// TFT 语料节形态参考（Q1-E3/E1 实读）：紧凑下标 0=NightElf（有
/// OpenCinematic）、2=Undead（无 OpenCinematic 有 EndCinematic）。
fn pending_of(crt: &CampaignRuntimeState, mode: i32, load_ok: bool) -> CampaignScenarioPending {
    crt.scenario_pending(mode, 0, load_ok)
}

/// V4/V7/V8 门序真值表（纯函数，零语料依赖）。
#[test]
fn scenario_branch_resolution_gate_order() {
    // 两门同命中 → OpenCinematic 优先且终局（raw goto END）。
    let p = CampaignScenarioPending {
        mode: 0,
        open_cine_present: true,
        open_cine_played: false,
        mission0_autostart: true,
        custom_w3f_parsed: false,
        mission_load_ok: true,
        open_cine_path: Some("a.mdl".into()),
        mission0_path: Some("m.w3x".into()),
        difficulty_select_idx: 0,
    };
    assert_eq!(
        p.resolve_branches(),
        vec![CampaignScenarioBranch::OpenCinematic {
            path: Some("a.mdl".into())
        }]
    );
    // 已播 bit60 → 落到 Mission0。
    let played = CampaignScenarioPending {
        open_cine_played: true,
        ..p.clone()
    };
    assert_eq!(
        played.resolve_branches(),
        vec![CampaignScenarioBranch::Mission0 {
            path: Some("m.w3x".into()),
            load_ok: true
        }]
    );
    // Mission0 装载失败（FUN_6f2afa40 返 0）→ 落穿背景支（raw 不跳转）。
    let failed = CampaignScenarioPending {
        mission_load_ok: false,
        ..played.clone()
    };
    assert_eq!(
        failed.resolve_branches(),
        vec![
            CampaignScenarioBranch::Mission0 {
                path: Some("m.w3x".into()),
                load_ok: false
            },
            CampaignScenarioBranch::Background {
                background_idx: Some(0),
                custom: false
            }
        ]
    );
    // 门域外（−2）：双门整段跳过 → 背景支 ShowScreen 域。
    let m2 = CampaignScenarioPending {
        mode: -2,
        ..failed.clone()
    };
    assert_eq!(
        m2.resolve_branches(),
        vec![CampaignScenarioBranch::Background {
            background_idx: None,
            custom: false
        }]
    );
    // −3 解析失败门 → 空支（装配跳过）。
    let m3fail = CampaignScenarioPending {
        mode: -3,
        custom_w3f_parsed: false,
        ..failed.clone()
    };
    assert!(m3fail.resolve_branches().is_empty());
    // −3 解析成功 → 自定义背景支。
    let m3ok = CampaignScenarioPending {
        custom_w3f_parsed: true,
        ..m3fail.clone()
    };
    assert_eq!(
        m3ok.resolve_branches(),
        vec![CampaignScenarioBranch::Background {
            background_idx: None,
            custom: true
        }]
    );
}

/// V2/V3/V5/V6/V9/V10 语料全链：实际 `dispatch_case(7,0x13)` 入口断言
/// 资源请求与状态变化（到期→支序 OpenCinematic→Mission0→背景→ShowScreen 域）。
#[test]
fn campaign_scenario_load_dispatch_full_chain() {
    let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testdata")
        .join("WarcraftIIIFrozenThrone");
    if !gamedir.join("Game.dll").is_file() {
        return;
    }
    let cfg = MenuConfig {
        datadir: Some(gamedir.to_string_lossy().into_owned()),
        headless: true,
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut m = assemble(&cfg).expect("assemble menu");
    m.rt.mgr.switch_screen(7).expect("to screen 7");
    m.rt.set_timer_clock(10.0);

    // 快照（mode=0 NightElf）：新档初值 bit60=0/bit59=1（E-0322 Q1-E6）。
    let fresh = m.campaign_rt.as_ref().expect("campaign_rt");
    let p0 = pending_of(fresh, 0, true);
    assert!(!p0.open_cine_played, "新档 bit60=0");
    assert!(p0.mission0_autostart, "新档 bit59=1");
    assert!(p0.open_cine_present, "TFT NightElf 在节（Q1-E3 ne=(1,0)）");
    m.rt.campaign_scenario_pending = Some(p0);

    // V2 到期①：OpenCinematic 支（实际 case 0x13 入口）。
    m.rt.dispatch_case(7, 0x13, 0);
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::CampaignScenarioLoad {
                mode: 0,
                branch: CampaignScenarioBranch::OpenCinematic { path: Some(_) }
            }
        )),
        "V2：开场未播放门→OpenCinematic 装载请求"
    );
    assert!(
        !m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::CampaignScenarioLoad {
                mode: 0,
                branch: CampaignScenarioBranch::Mission0 { .. }
            }
        )),
        "V4：两门同命中时 Mission0 门不再咨询（raw goto END）"
    );
    assert!(super::apply_scenario_branches(&mut m), "V2 消费");
    let crt = m.campaign_rt.as_ref().expect("campaign_rt");
    assert!(
        crt.progress.is_open_cinematic_played(0),
        "V2 写序：bit60 置位（FUN_6f22ba00(idx,1)）"
    );
    assert_eq!(crt.progress.difficulty, 1, "难度回写 select_idx 0→NORMAL");
    let cine = crt.pending_cinematic_load.clone().expect("cinematic 请求");
    assert_eq!(cine.kind, crate::glue::campaign::ITEM_TYPE_CINEMATIC);
    assert_eq!(
        cine.path, "IntroX",
        "NightElf OpenCinematic 节值（e0322 探针钉值）"
    );

    // V3 到期②：bit60 已置 → Mission0 支（难度读数 1→HARD 显变）。
    let played = m
        .campaign_rt
        .as_ref()
        .expect("campaign_rt")
        .scenario_pending(0, 1, true);
    assert!(played.open_cine_played, "快照刷新面：bit60=1");
    m.rt.campaign_scenario_pending = Some(played);
    m.rt.dispatch_case(7, 0x13, 0);
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::CampaignScenarioLoad {
                mode: 0,
                branch: CampaignScenarioBranch::Mission0 { load_ok: true, .. }
            }
        )),
        "V3：bit59→Mission0 自动启动请求"
    );
    assert!(
        m.rt.mgr.leave_flag & 0xffff == 0xffff,
        "V3 分派侧：离场旗 |=0xffff（DAT_6fb662e8 全清镜像）"
    );
    assert!(super::apply_scenario_branches(&mut m));
    let crt = m.campaign_rt.as_ref().expect("campaign_rt");
    assert!(
        !crt.progress.is_mission0_autostart(0),
        "V3 写序：bit59 清（FUN_6f22b540(idx,0)）"
    );
    assert_eq!(crt.progress.difficulty, 2, "V3 难度回写 select_idx 1→HARD");
    let mission = crt.pending_mission_load.clone().expect("mission 请求");
    assert_eq!(mission.kind, crate::glue::campaign::ITEM_TYPE_MISSION_MAP);
    assert_eq!(mission.difficulty, 2);

    // V5 到期③：两门均不命中 → 背景回落 + (7,0x14) 未登记→停摆臂（机制层钉——本测试
    // 经裸 `mgr.switch_screen(7)` 不走切屏同步；R514 起产品路径登记 Death 1.000s 建柄）。
    m.rt.dispatch_case(7, 0x13, 0);
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::CampaignScenarioLoad {
                mode: 0,
                branch: CampaignScenarioBranch::Background {
                    background_idx: Some(0),
                    custom: false
                }
            }
        )),
        "V5：两门均不命中→背景支 idx=mode"
    );
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::TimerMediaAbsent {
                screen: 7,
                tag: 0x14,
                ..
            }
        )),
        "V5：arm tag0x14 未登记→FUN_6f7c0480 停摆臂（机制层；U5 时长源已由 R514 接入）"
    );
    assert!(super::apply_scenario_branches(&mut m));
    assert_eq!(
        m.campaign_rt
            .as_ref()
            .unwrap()
            .active_background_model
            .as_deref(),
        Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl"),
        "V5：背景模型按目录解析（\"%s_V%d\"）"
    );

    // V9 重复到期支序收口：①②③=OpenCinematic→Mission0→Background（位面状态机）。
    let scen: Vec<_> =
        m.rt.log
            .iter()
            .filter_map(|e| match e {
                ActionEvent::CampaignScenarioLoad { mode: 0, branch } => Some(branch.clone()),
                _ => None,
            })
            .collect();
    assert_eq!(scen.len(), 3, "三次到期三支");
    assert!(matches!(
        scen[0],
        CampaignScenarioBranch::OpenCinematic { .. }
    ));
    assert!(matches!(scen[1], CampaignScenarioBranch::Mission0 { .. }));
    assert!(matches!(scen[2], CampaignScenarioBranch::Background { .. }));

    // V6 mode=−2：门域外 → ShowScreen 域背景（FUN_6f215030）。
    let m2 = m
        .campaign_rt
        .as_ref()
        .unwrap()
        .scenario_pending(-2, 0, true);
    m.rt.campaign_scenario_pending = Some(m2);
    m.rt.dispatch_case(7, 0x13, 0);
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::CampaignScenarioLoad {
                mode: -2,
                branch: CampaignScenarioBranch::Background {
                    background_idx: None,
                    ..
                }
            }
        )),
        "V6：−2 门域外→背景支 ShowScreen 域"
    );
    assert!(super::apply_scenario_branches(&mut m));
    assert_eq!(
        m.campaign_rt
            .as_ref()
            .unwrap()
            .active_background_model
            .as_deref(),
        Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl"),
        "V6：ShowScreen=0 → 紧凑下标 0 背景"
    );

    // V7 Mission0 装载失败落穿：Undead（idx2 无 OpenCinematic）+bit59=1+load_ok=false
    // → 同批 Mission0+Background 两条、0x14 布防恰一次。
    m.campaign_rt.as_mut().unwrap().pending_mission_load = None;
    let crt = m.campaign_rt.as_mut().unwrap();
    crt.progress.set_mission0_autostart(2, true);
    let m2 = crt.scenario_pending(2, 0, false);
    assert!(
        !m2.open_cine_present,
        "Undead 无 OpenCinematic（Q1-E3 ud=(0,1)）"
    );
    m.rt.campaign_scenario_pending = Some(m2);
    m.rt.dispatch_case(7, 0x13, 0);
    let tail: Vec<_> =
        m.rt.log
            .iter()
            .rev()
            .take_while(|e| !matches!(e, ActionEvent::Dispatched { .. }))
            .filter_map(|e| match e {
                ActionEvent::CampaignScenarioLoad { mode: 2, branch } => Some(branch.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
    assert_eq!(tail.len(), 2, "V7：落穿同批两支");
    assert!(matches!(
        tail[0],
        CampaignScenarioBranch::Mission0 { load_ok: false, .. }
    ));
    assert!(matches!(
        tail[1],
        CampaignScenarioBranch::Background {
            background_idx: Some(2),
            custom: false
        }
    ));
    assert!(super::apply_scenario_branches(&mut m));
    assert!(
        !m.campaign_rt
            .as_ref()
            .unwrap()
            .progress
            .is_mission0_autostart(2),
        "V7：bit59 仍清（失败不回滚位面——raw 先清后装）"
    );
    assert!(
        m.campaign_rt
            .as_ref()
            .unwrap()
            .pending_mission_load
            .is_none(),
        "V7：load_ok=false 不建装载请求（落穿背景）"
    );
}

/// V8/V10：入场跟进布防（E-0149④ 0.001s）→真实 `pump_case_timers` 到期
/// →实际 case 0x13 入口；−1/−3/缺席不布防（U1/U2 承载）。
#[test]
fn campaign_entry_followup_arm_and_real_expiry() {
    let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testdata")
        .join("WarcraftIIIFrozenThrone");
    if !gamedir.join("Game.dll").is_file() {
        return;
    }
    let cfg = MenuConfig {
        datadir: Some(gamedir.to_string_lossy().into_owned()),
        headless: true,
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut m = assemble(&cfg).expect("assemble menu");
    m.rt.set_timer_clock(5.0);
    // 缺席（U1 首入值域未证）＝不布防。
    assert!(!super::campaign_entry_followup_arm(&mut m));
    // −1（BackButton 延迟路自有布防）＝此臂不布防。
    if let Some(crt) = m.campaign_rt.as_ref() {
        m.rt.campaign_scenario_pending = Some(crt.scenario_pending(-1, 0, true));
    }
    assert!(!super::campaign_entry_followup_arm(&mut m));
    // −3（入场跟进 −3 分支不布防）＝此臂不布防（U2）。
    if let Some(crt) = m.campaign_rt.as_ref() {
        m.rt.campaign_scenario_pending = Some(crt.scenario_pending(-3, 0, true));
    }
    assert!(!super::campaign_entry_followup_arm(&mut m));
    // mode=0：else 形布防 @0.001s（FUN_6f7c0420 拆旧替换域同 (7,0x13)）。
    if let Some(crt) = m.campaign_rt.as_ref() {
        m.rt.campaign_scenario_pending = Some(crt.scenario_pending(0, 0, true));
    }
    assert!(super::campaign_entry_followup_arm(&mut m));
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::TimerArmed {
                screen: 7,
                tag: 0x13,
                site_va: crate::glue::evtrt::FN_CAMPAIGN_ENTRY_FOLLOWUP,
                armed_duration,
                ..
            } if (*armed_duration - 0.001).abs() < 1e-6
        )),
        "V10：入场跟进 arm tag0x13 @0.001s（E-0149④ 0x3a83126f）"
    );
    // 真实到期→实际 case 0x13 入口→OpenCinematic 支→消费。
    assert_eq!(m.pump_case_timers(5.01), 1, "0.001s 后到期回投");
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::TimerExpired {
                screen: 7,
                tag: 0x13
            }
        )),
        "V10：tag0x13 墙钟到期（E-0170 泵）"
    );
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::CampaignScenarioLoad {
                mode: 0,
                branch: CampaignScenarioBranch::OpenCinematic { .. }
            }
        )),
        "V10：实际 case 0x13 入口→OpenCinematic 支"
    );
    assert!(super::apply_scenario_branches(&mut m));
    assert!(
        m.campaign_rt
            .as_ref()
            .unwrap()
            .progress
            .is_open_cinematic_played(0),
        "V10：状态变化（bit60 置位）"
    );
    assert!(
        m.campaign_rt
            .as_ref()
            .unwrap()
            .pending_cinematic_load
            .is_some(),
        "V10：资源请求待接状态在场"
    );
}

/// V1 域保持：无待决域语境的 0x13 到期回落既有路由承载（Recorded 形状）。
#[test]
fn campaign_scenario_none_pending_falls_back_to_route() {
    let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testdata")
        .join("WarcraftIIIFrozenThrone");
    if !gamedir.join("Game.dll").is_file() {
        return;
    }
    let cfg = MenuConfig {
        datadir: Some(gamedir.to_string_lossy().into_owned()),
        headless: true,
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut m = assemble(&cfg).expect("assemble menu");
    m.rt.mgr.switch_screen(7).expect("to screen 7");
    m.rt.set_timer_clock(1.0);
    m.rt.campaign_scenario_pending = None;
    let since = m.rt.log.len();
    m.rt.dispatch_case(7, 0x13, 0);
    assert!(
        !m.rt.log[since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::CampaignScenarioLoad { .. })),
        "V1：无待决域不产支"
    );
    assert!(
        m.rt.mgr.log.iter().any(|e| matches!(
            e,
            crate::glue::screenmgr::ScreenEvent::Ext(
                crate::glue::screenmgr::ExtEvent::CaseRouted {
                    screen: 7,
                    code: 0x13,
                    ..
                }
            )
        )),
        "V1：回落既有路由承载（CaseRouted 登记形状——0x13 在 case 表，无路由执行行）"
    );
}
