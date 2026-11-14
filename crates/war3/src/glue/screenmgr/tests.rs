use super::*;
use crate::fdf::cframe::DefNode;

/// E-0166 ① MainMenu 顶层帧名集（合成树；类型按三元组表）。
fn main_menu_defs() -> DefNode {
    let frame = |name: &str, kind: &str| DefNode {
        fdf_kind: Some(kind.to_string()),
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None, // 屏根由工厂建；此处子树挂屏根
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
        name: Some(name.to_string()),
        children: vec![],
    };
    DefNode {
        fdf_kind: None,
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
    // 非扩屏段屏显式拒绝（登记沿留；扩屏段后 5=Skirmish 已支持——
    // 本断言改 10=LocalMultiplayerLoad〔无已产品化 case 表，扩屏段外〕）。
    assert_eq!(
        m.build_screen(10, None),
        Err(BuildError::UnimplementedScreen(10))
    );
}

/// SetScreen 状态机：卸载旧屏（slot54 形）→ 当前屏写；未构建屏显式错。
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
    // 未构建屏 → 显式错（模型两步承载：构建→切换）。
    assert_eq!(m.set_screen(4, 0), Err(BuildError::UnimplementedScreen(4)));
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

/// Options OK→case0x16 消费闭环：清 SUSPEND 前置 + SetScreen([+0x180]=2)。
#[test]
fn delayed_options_ok_roundtrip() {
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(3, Some(&options_defs())).expect("Options");
    m.build_screen(2, Some(&main_menu_defs())).expect("MM");
    m.set_screen(3, 0).unwrap();
    m.write_options_ok_delayed().unwrap();
    assert!(!m.suspend, "OK 流清 SUSPEND 由 case 动作侧（此处未置位）");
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
    // 目标屏未构建（模式 id=10 LMLoad 未扩屏）→ 支持域门透传。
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
