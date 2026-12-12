use super::*;
use crate::fdf::cframe::DefNode;

/// E-0166 ① MainMenu 顶层帧名集（合成树；类型按三元组表）。
fn main_menu_defs() -> DefNode {
    let frame = |name: &str, kind: &str| DefNode {
        fdf_kind: Some(kind.to_string()),
        tree_id: None,
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None,
        tree_id: None, // 屏根由工厂建；此处子树挂屏根
        name: None,
        children: vec![
            frame("WarCraftIIILogo", "SPRITE"),
            frame("RealmSelect", "FRAME"),
            frame("ControlLayer", "FRAME"),
            frame("SinglePlayerButton", "GLUETEXTBUTTON"),
            frame("BattleNetButton", "GLUETEXTBUTTON"),
            frame("LocalAreaNetworkButton", "GLUETEXTBUTTON"),
            frame("OptionsButton", "GLUETEXTBUTTON"),
            frame("CreditsButton", "GLUETEXTBUTTON"),
            frame("ExitButton", "GLUETEXTBUTTON"),
            frame("RealmSelectOKButton", "GLUETEXTBUTTON"),
            frame("RealmSelectCancelButton", "GLUETEXTBUTTON"),
            frame("RealmButton", "GLUEBUTTON"),
            frame("RealmListContainer", "FRAME"),
        ],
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
        children: vec![
            frame("GameplayButton", "GLUETEXTBUTTON"),
            frame("VideoButton", "GLUETEXTBUTTON"),
            frame("SoundButton", "GLUETEXTBUTTON"),
            frame("OKButton", "GLUETEXTBUTTON"),
            frame("CancelButton", "GLUETEXTBUTTON"),
        ],
    }
}

/// E-0166 ② SP 九按钮（合成树；槽55 表绑定输入）。
fn single_player_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: [
            "CancelButton",
            "CampaignButton",
            "LoadSavedButton",
            "ViewReplayButton",
            "SkirmishButton",
            "CustomCampaignButton",
            "AddProfileButton",
            "DeleteProfileButton",
            "SelectProfileButton",
        ]
        .iter()
        .map(|n| DefNode {
            fdf_kind: Some("GLUETEXTBUTTON".to_string()),
            tree_id: None,
            name: Some((*n).to_string()),
            children: vec![],
        })
        .collect(),
    }
}

/// 工厂链全序：就绪门→惰性解析→构建→槽55 装载（E-0166 MM 表 14 字段域）。
#[test]
fn factory_chain_builds_main_menu() {
    let mut m = GlueMgr::new();
    // 门未开 → NotReady（显式，不静默）。
    assert_eq!(
        m.build_screen(2, Some(&main_menu_defs())),
        Err(BuildError::NotReady)
    );
    m.set_ready();
    let root = m.build_screen(2, Some(&main_menu_defs())).expect("MM 构建");
    let built: Vec<&ScreenEvent> = m
        .log
        .iter()
        .filter(|e| matches!(e, ScreenEvent::ScreenBuilt { .. }))
        .collect();
    assert_eq!(built.len(), 1);
    match built[0] {
        ScreenEvent::ScreenBuilt {
            index,
            class,
            controls,
            slot55_bound,
            ..
        } => {
            assert_eq!(*index, 2);
            assert_eq!(*class, "CMainMenu");
            assert_eq!(
                *controls, 9,
                "13 子帧中 9 个 GLUE 族走派生表路由（8 GLUETEXTBUTTON+1 GLUEBUTTON）"
            );
            assert_eq!(
                *slot55_bound, 12,
                "14 字段行中 CTextFrame/子屏工厂两行合成树外=NameMiss"
            );
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        m.log
            .iter()
            .find(|e| matches!(e, ScreenEvent::LazyBuilderResolved)),
        Some(ScreenEvent::LazyBuilderResolved)
    ));
    // 槽55 字段域：+0x224=SinglePlayerButton（E-0166 ①）。
    let sp = m.arena.find_child("SinglePlayerButton").expect("按钮登记");
    let screen = m.screen(2).unwrap();
    assert_eq!(screen.field_domain.get(0x224), Some(sp));
    assert_eq!(m.arena.body(sp).parent.map(|f| f.0), Some(root));
    // 控件族子帧在册。
    assert_eq!(
        screen.controls.iter().map(|(_, c)| *c).collect::<Vec<_>>(),
        vec![
            "GLUETEXTBUTTON",
            "GLUETEXTBUTTON",
            "GLUETEXTBUTTON",
            "GLUETEXTBUTTON",
            "GLUETEXTBUTTON",
            "GLUETEXTBUTTON",
            "GLUETEXTBUTTON",
            "GLUETEXTBUTTON",
            "GLUEBUTTON",
        ]
    );
}

/// Title 纯代码屏：无 FDF、无槽55（E-0059/E-0102 事实⑦）。
#[test]
fn title_pure_code_screen() {
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(0, None).expect("Title 无需 FDF");
    let s = m.screen(0).unwrap();
    assert_eq!(s.class, "CTitle");
    assert_eq!(s.field_domain.bound_count(), 0);
    assert!(s.controls.is_empty());
    // 非扩屏段屏显式拒绝（登记沿留；扩屏段后 5=Skirmish/10=LMLoad〔E-0270/
    // E-0271 消费刀扩入〕已支持——本断言改 16=BattleNetChatroom〔返回路径
    // 未闭合〕/17=QuickReplayDialog：支持门先于 FDF 通道判）。
    assert_eq!(
        m.build_screen(16, None),
        Err(BuildError::UnimplementedScreen(16))
    );
    assert_eq!(
        m.build_screen(17, None),
        Err(BuildError::UnimplementedScreen(17))
    );
}

/// SetScreen 状态机（FUN_6f2e6520 逐句序——E-0273 事实③收口）：守卫→离场
/// 旗→三域清→卸载→哨兵→通知→特殊→目标写→工厂成败；同屏非强制=no-op。
#[test]
fn set_screen_unloads_and_switches() {
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(2, Some(&main_menu_defs())).expect("MM");
    m.build_screen(3, Some(&options_defs())).expect("Options");
    assert_eq!(m.current, None, "构造初值 NO_SCREEN 态");
    assert_eq!(m.set_screen(2, 0), Ok(()));
    assert_eq!(m.current, Some(2));
    assert_eq!(m.set_screen(3, 0), Ok(()));
    assert_eq!(m.current, Some(3));
    assert!(m.screen(2).unwrap().unloaded, "旧屏 slot54 卸载位");
    assert!(matches!(
        m.log.last(),
        Some(ScreenEvent::CurrentScreenSet { index: 3 })
    ));
    // 逐句序断言（E-0273 事实③：旗→三域清→卸载→哨兵清→通知→非 0xc 特殊
    // →目标写；首切无旧屏=三域清/卸载/哨兵清缺席）。
    let kinds = |m: &GlueMgr| -> Vec<&'static str> {
        m.log
            .iter()
            .filter_map(|e| match e {
                ScreenEvent::Ext(ExtEvent::SetScreenLeaveFlag) => Some("flag"),
                ScreenEvent::Ext(ExtEvent::OrchestrationFieldsCleared) => Some("fields"),
                ScreenEvent::ScreenUnloaded { .. } => Some("unload"),
                ScreenEvent::CurrentScreenCleared => Some("cleared"),
                ScreenEvent::Ext(ExtEvent::MgrBaseNotified) => Some("notify"),
                ScreenEvent::Ext(ExtEvent::NonScoreSpecialBranch { .. }) => Some("special"),
                ScreenEvent::CurrentScreenSet { .. } => Some("set"),
                _ => None,
            })
            .collect()
    };
    // 首切（None→2）：无旧屏——旗→通知→特殊→写。
    let first = kinds(&m);
    assert!(first.starts_with(&["flag", "notify", "special"]));
    // 二切（2→3）：旧屏在场——旗→三域清→卸载→哨兵清→通知→特殊→写。
    let log2 = m.log.len();
    m.set_screen(2, 0).unwrap();
    let second: Vec<&'static str> = kinds(&m)[first.len()..].to_vec();
    let _ = log2;
    assert_eq!(
        second,
        vec!["flag", "fields", "unload", "cleared", "notify", "special", "set"],
        "FUN_6f2e6520 逐句序（旧屏在场全序）"
    );
    // 0xc 目标 → 非 ScoreScreen 特殊分支跳过（E-0008：枚举 12=SS）。
    m.build_screen(12, Some(&main_menu_defs()))
        .expect("SS 域外树");
    m.set_screen(12, 0).unwrap();
    assert!(
        !m.log.iter().any(|e| matches!(
            e,
            ScreenEvent::Ext(ExtEvent::NonScoreSpecialBranch { target: 12 })
        )),
        "目标 0xc：FUN_6f3392c0/FUN_6f2c2720 不达"
    );
    // 同屏重入：体首守卫不过=整段跳过（零新事件）。
    let n = m.log.len();
    assert_eq!(m.set_screen(12, 0), Ok(()));
    assert_eq!(m.log.len(), n, "同屏非强制零事件零副作用");
    assert_eq!(m.current, Some(12));
    // 未构建屏 → 工厂失败面（E-0273 证序：旧屏卸载先行+哨兵 0x11+Err）。
    assert_eq!(m.set_screen(4, 0), Err(BuildError::UnimplementedScreen(4)));
    assert_eq!(m.current, None, "mgr+0x180=0x11 哨兵态");
    assert!(m.screen(12).unwrap().unloaded, "失败序旧屏卸载先行");
    assert!(m.log.iter().any(|e| matches!(
        e,
        ScreenEvent::Ext(ExtEvent::ScreenFactoryFailed { target: 4 })
    )));
}

/// MainMenu 延迟切屏闭环（E-0121 事实②）：写 +0x250=4 → case0x19 消费
/// → SetScreen(4)；==1 Loading 跳过；==0xf BN 对话框沿留事件。
#[test]
fn delayed_screen_roundtrip_main_menu() {
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(2, Some(&main_menu_defs())).expect("MM");
    m.build_screen(4, Some(&single_player_defs()))
        .expect("SP（首批，E-0166 ② 九按钮）");
    m.set_screen(2, 0).unwrap();
    // case0（SinglePlayerButton）→ 延迟写 4。
    m.request_delayed_main_menu(4).unwrap();
    assert_eq!(
        m.screen(2)
            .unwrap()
            .delayed_value(targets::DELAYED_FIELD_MAIN),
        Some(4)
    );
    // case0x19 消费 → SetScreen([+0x250]) → current=4。
    m.consume_delayed_main_menu().unwrap();
    assert_eq!(m.current, Some(4));
    // ==1：Loading 跳过（载入流自管）。
    m.request_delayed_main_menu(1).unwrap();
    m.consume_delayed_main_menu().unwrap();
    assert_eq!(m.current, Some(4), "==1 不切屏");
    assert!(matches!(
        m.log.last(),
        Some(ScreenEvent::DelayedLoadingSkip { screen: 2 })
    ));
    // ==0xf：BN Gateways 对话框链沿留事件。
    m.request_delayed_main_menu(targets::DELAYED_BNET_GATEWAYS)
        .unwrap();
    m.consume_delayed_main_menu().unwrap();
    assert!(matches!(
        m.log.last(),
        Some(ScreenEvent::DelayedBnetGateways { screen: 2 })
    ));
}

/// Options OK→case0x16 消费闭环：SUSPEND|=1 前置 + SetScreen([+0x180]=2)。
///
/// SUSPEND 生命周期（E-0273 事实③①收口）：SetScreen 体首离场旗 |=1（位0=
/// suspend 同步）——入场即置位；OK 流清 SUSPEND（FUN_6f29b6b0 内）在
/// `evtrt::options_ok` case 动作侧，本 mgr 层直调不达。
#[test]
fn delayed_options_ok_roundtrip() {
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(3, Some(&options_defs())).expect("Options");
    m.build_screen(2, Some(&main_menu_defs())).expect("MM");
    m.set_screen(3, 0).unwrap();
    assert!(
        m.suspend,
        "SetScreen 体首 |=1（FUN_6f2e6520 第二句——E-0273）"
    );
    m.write_options_ok_delayed().unwrap();
    assert!(
        m.suspend,
        "清 SUSPEND 在 case 动作侧（evtrt::options_ok）——mgr 层不达"
    );
    m.consume_delayed_options().unwrap();
    assert!(m.suspend, "case0x16 SUSPEND|=1 前置");
    assert_eq!(m.current, Some(2), "SetScreen([esi+0x180]=2 MainMenu)");
}

/// SP 模式字段→case0x1a 消费闭环（E-0122②⑤ + E-0063 CALLERS host
/// 0x6f2d2a80 行 ObjectField{esi,0x2c0}）：模式写 → 离场旗标|=1 +
/// SetScreen([+0x2c0])；字段未写=FieldUnset 结构化；目标未扩=支持域门。
#[test]
fn delayed_single_player_mode_roundtrip() {
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(4, Some(&single_player_defs()))
        .expect("SP（首批，E-0166 ② 九按钮）");
    m.build_screen(2, Some(&main_menu_defs())).expect("MM");
    m.set_screen(4, 0).unwrap();
    // Cancel（id 2）→ 模式字段写 → case0x1a 消费 → MainMenu。
    m.request_mode_select(2).unwrap();
    assert_eq!(
        m.screen(4)
            .unwrap()
            .delayed_value(crate::glue::cases::MODE_ID_FIELD),
        Some(2),
        "this+0x2c0=2（FUN_6f2e4580 体级定案）"
    );
    m.consume_delayed_single_player().unwrap();
    assert_eq!(m.current, Some(2), "SetScreen([esi+0x2c0]=2 MainMenu)");
    assert_eq!(m.leave_flag & 1, 1, "离场旗标 _DAT_6fb662e8|=1（E-0122⑤）");
    assert!(
        m.suspend,
        "位0 同步 suspend（route_case LeaveFlagSet 同口径）"
    );
    assert!(m.log.iter().any(|e| matches!(
        e,
        ScreenEvent::Ext(ExtEvent::LeaveFlagSet {
            screen: 4,
            code: 0x1a,
            ..
        })
    )));
    // 字段未写 → FieldUnset（构造初值未证不猜——区别于旧 UnimplementedScreen 约定）。
    let mut fresh = GlueMgr::new();
    fresh.set_ready();
    fresh.build_screen(4, Some(&single_player_defs())).unwrap();
    assert_eq!(
        fresh.consume_delayed_single_player(),
        Err(BuildError::FieldUnset {
            screen: 4,
            field: crate::glue::cases::MODE_ID_FIELD
        })
    );
    // 目标屏未构建（模式 id=10 LMLoad 已扩入支持域但本测试未建）→ 门透传。
    fresh.request_mode_select(10).unwrap();
    assert_eq!(
        fresh.consume_delayed_single_player(),
        Err(BuildError::UnimplementedScreen(10))
    );
    // 本屏未构建 → 同门。
    let mut none = GlueMgr::new();
    none.set_ready();
    assert_eq!(
        none.request_mode_select(2),
        Err(BuildError::UnimplementedScreen(4))
    );
    assert_eq!(
        none.consume_delayed_single_player(),
        Err(BuildError::UnimplementedScreen(4))
    );
}

/// Cancel 直切原语（FUN_6f2e4xx0(N) 消费端，E-0064③/E-0126③）：DirectSwitch
/// 登记+switch_to；目标未构建显式错（kbdnav 槽21 N 表/route_case case1 共用）。
#[test]
fn direct_switch_primitive() {
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(13, Some(&main_menu_defs()))
        .expect("VR（E-0126 合成树域外——任意 FDF 树即可）");
    m.build_screen(4, Some(&single_player_defs())).expect("SP");
    m.set_screen(13, 0).unwrap();
    m.direct_switch(13, 4).unwrap();
    assert_eq!(m.current, Some(4));
    assert!(m.screen(13).unwrap().unloaded);
    assert!(m.log.iter().any(|e| matches!(
        e,
        ScreenEvent::Ext(ExtEvent::DirectSwitch {
            screen: 13,
            target: 4
        })
    )));
    // 目标未构建 → 显式错（结构化未实现分支）。
    assert_eq!(
        m.direct_switch(4, 10),
        Err(BuildError::UnimplementedScreen(10))
    );
}

/// 全局切屏请求（MainMenu case0x16 → DAT_6fb69028=2 → FUN_6f2e2790 形消费）。
#[test]
fn global_screen_request() {
    let mut m = GlueMgr::new();
    m.write_global_request(2);
    assert_eq!(m.global_request, Some(2));
    assert!(matches!(
        m.log.last(),
        Some(ScreenEvent::GlobalRequestWritten { value: 2 })
    ));
}
