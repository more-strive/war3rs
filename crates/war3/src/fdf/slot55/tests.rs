use super::*;
use crate::fdf::cframe::{FrameArena, FrameId};

fn arena_with_buttons() -> (FrameArena, Vec<FrameId>) {
    let mut a = FrameArena::new();
    let names = [
        "SinglePlayerButton",
        "BattleNetButton",
        "LocalAreaNetworkButton",
        "OptionsButton",
        "CreditsButton",
        "ExitButton",
        "RealmSelectOKButton",
        "RealmSelectCancelButton",
        "RealmButton",
        "ControlLayer",
        "WarCraftIIILogo",
        "RealmSelect",
        "RealmListContainer",
        "CTextFrame(代码建)",
        "子屏递归工厂",
    ];
    let root = a.build_from_defs(&super::super::cframe::DefNode {
        fdf_kind: Some("FRAME".into()),
        tree_id: None,
        name: Some("MainMenuFrame".into()),
        children: names
            .iter()
            .map(|n| super::super::cframe::DefNode {
                fdf_kind: Some("GLUETEXTBUTTON".into()),
                tree_id: None,
                name: Some((*n).to_string()),
                children: vec![],
            })
            .collect(),
    });
    let mut ids: Vec<FrameId> = names
        .iter()
        .map(|n| a.find_child(n).expect("按钮已登记"))
        .collect();
    ids.push(root);
    (a, ids)
}

/// MM 表展开行数：15 条 Fixed = 15 展开行（E-0166 事实① 全表）。
#[test]
fn main_menu_table_shape() {
    let expanded: Vec<_> = MAIN_MENU_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .collect();
    assert_eq!(expanded.len(), 15);
    // helper 八对事件号（E-0102 MainMenu 注册集 {0,1,3,4,5,12,18,19}）。
    let events: Vec<u32> = expanded.iter().filter_map(|r| r.event).collect();
    assert_eq!(events, vec![0, 1, 3, 4, 5, 12, 18, 19]);
    // BattleNet 门行恰 2（BattleNetButton+RealmButton）。
    assert_eq!(expanded.iter().filter(|r| r.enable_gate).count(), 2);
    // 临时柄不入字段（RealmListContainer field=None）。
    assert!(expanded
        .iter()
        .any(|r| r.name == "RealmListContainer" && r.field.is_none()));
}

/// SP 表 19 条 + 事件集（E-0102 SP {0,1,2,3,4,6,7,8,9}）。
#[test]
fn single_player_table_shape() {
    let expanded: Vec<_> = SINGLE_PLAYER_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .collect();
    assert_eq!(expanded.len(), 19);
    let mut events: Vec<u32> = expanded.iter().filter_map(|r| r.event).collect();
    events.sort();
    assert_eq!(events, vec![0, 1, 2, 3, 4, 6, 7, 8, 9]);
}

/// Options 表 14 行（w37 判读收口：五名钮+九直发——注册段 asm
/// `0x6f290b8e..` 原序）+ 事件号连续 0..0xe 缺 5 + 列族九行标记。
#[test]
fn options_table_shape() {
    assert_eq!(OPTIONS_TABLE.index, 3);
    assert_eq!(OPTIONS_TABLE.slot55_va, 0x6f29_02c0);
    let expanded: Vec<_> = OPTIONS_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    assert_eq!(expanded.len(), 14, "五名钮+九直发");
    // 事件号全集 = {0,1,2,3,4,6,7,8,9,0xa,0xb,0xc,0xd,0xe}（无 5——
    // E-0120① 分发 24 标签无 case5 同构）。
    let mut events: Vec<u32> = expanded.iter().filter_map(|r| r.event).collect();
    events.sort();
    assert_eq!(
        events,
        vec![0, 1, 2, 3, 4, 6, 7, 8, 9, 0xa, 0xb, 0xc, 0xd, 0xe]
    );
    // 直发九行列族标记（0x400c0064 域承载；五名钮标准通道）。
    let column = expanded.iter().filter(|r| r.column_channel).count();
    assert_eq!(column, 9);
    // 注册段 asm 字段×payload 锚（三例抽验：MusicCheckBox+0x278→6、
    // GammaSlider+0x238→0xc、TextureQualityMenu+0x244→0xe）。
    for (name, field, event) in [
        ("MusicCheckBox", 0x278, 6),
        ("GammaSlider", 0x238, 0xc),
        ("TextureQualityMenu", 0x244, 0xe),
    ] {
        let row = expanded
            .iter()
            .find(|r| r.name == name)
            .unwrap_or_else(|| panic!("{name} 在表"));
        assert_eq!(row.event, Some(event), "{name} payload");
        assert_eq!(row.field, Some(field), "{name} 字段域");
    }
    // 13 屏集合在册 + 鼠标准入面（named_pairs_for 优先槽55 表=14 对）。
    assert_eq!(BIND_TABLES.len(), 13);
    assert!(bind_table_for(3).is_some());
    assert_eq!(
        crate::glue::events::named_pairs_for(3).len(),
        14,
        "Options 鼠标准入=14 行"
    );
}

/// SS 表展开：Loop 4+5+4 展开（E-0166 ③：列族 id 5..9、tab 0..3、双循环共享界）。
#[test]
fn score_screen_table_expansion() {
    let expanded: Vec<_> = SCORE_SCREEN_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .collect();
    // 9 Fixed + 13 Loop 展开行。
    assert_eq!(expanded.len(), 9 + 4 + 5 + 4);
    // tab 循环：事件 0..3、字段 +0x1b8+i*4。
    let tab0 = expanded
        .iter()
        .find(|r| r.name == "ScoreScreenTabButton0")
        .unwrap();
    assert_eq!(tab0.event, Some(0));
    assert_eq!(tab0.field, Some(0x1b8));
    let tab3 = expanded
        .iter()
        .find(|r| r.name == "ScoreScreenTabButton3")
        .unwrap();
    assert_eq!(tab3.event, Some(3));
    assert_eq!(tab3.field, Some(0x1b8 + 3 * 4));
    // 列族：事件 5..9（列族通道）。
    let col4 = expanded
        .iter()
        .find(|r| r.name == "ScoreScreen5ColumnButton4")
        .unwrap();
    assert_eq!(col4.event, Some(9));
    assert!(col4.column_channel);
    // TeamsButton 列族事件 10。
    let teams = expanded
        .iter()
        .find(|r| r.name == "ScoreScreenTeamsButton")
        .unwrap();
    assert_eq!(teams.event, Some(10));
    assert!(teams.column_channel);
}

/// 绑定执行：字段挂接写站形（新帧 ++、旧帧 --；零释放仅当旧帧无其余引用）。
#[test]
fn bind_row_field_attach_and_miss() {
    let (mut arena, ids) = arena_with_buttons();
    let (sp, bn) = (ids[0], ids[1]);
    let mut domain = FieldDomain::new();
    let row = ExpandedRow {
        name: "SinglePlayerButton".into(),
        event: Some(0),
        field: Some(0x224),
        kind: "GLUETEXTBUTTON".into(),
        enable_gate: false,
        column_channel: false,
    };
    let out = bind_row(&mut domain, &mut arena, &row, false);
    assert_eq!(
        out,
        vec![
            BindEvent::FieldAttached {
                name: "SinglePlayerButton".into(),
                offset: 0x224,
                frame: sp.0,
                previous: None,
            },
            BindEvent::EventRegistered {
                name: "SinglePlayerButton".into(),
                event: 0,
                column_channel: false,
            },
        ]
    );
    assert_eq!(domain.get(0x224), Some(sp));
    assert_eq!(arena.body(sp).refcount, 2); // 树挂 1 + 字段挂 1
                                            // 重绑同槽：旧帧 --（树引用仍在→不归零不释放）；新帧 ++。
    let row_bn = ExpandedRow {
        name: "BattleNetButton".into(),
        event: Some(1),
        field: Some(0x224),
        kind: "GLUETEXTBUTTON".into(),
        enable_gate: false,
        column_channel: false,
    };
    let out = bind_row(&mut domain, &mut arena, &row_bn, false);
    assert_eq!(domain.get(0x224), Some(bn));
    assert!(!out.contains(&BindEvent::OldFieldReleased { frame: sp.0 }));
    assert_eq!(arena.body(sp).refcount, 1);
    assert_eq!(arena.body(bn).refcount, 2);
    // 零释放路：无树引用的孤立帧绑后再被顶掉 → 计数归零释放。
    let lone = arena.frame_new(
        None,
        0,
        0,
        super::super::cframe::targets::CFRAME_VT_MAIN,
        super::super::cframe::targets::CFRAME_VT_SUB,
        Some("LoneFrame"),
    );
    arena.register_child_name("LoneFrame", lone);
    let row_lone = ExpandedRow {
        name: "LoneFrame".into(),
        event: None,
        field: Some(0x300),
        kind: "FRAME".into(),
        enable_gate: false,
        column_channel: false,
    };
    let _ = bind_row(&mut domain, &mut arena, &row_lone, false);
    assert_eq!(arena.body(lone).refcount, 1);
    // bn 顶掉 lone（0x300 槽重绑）。
    let row_bn_300 = ExpandedRow {
        name: "BattleNetButton".into(),
        event: None,
        field: Some(0x300),
        kind: "GLUETEXTBUTTON".into(),
        enable_gate: false,
        column_channel: false,
    };
    let out = bind_row(&mut domain, &mut arena, &row_bn_300, false);
    assert_eq!(domain.get(0x300), Some(bn));
    assert!(out.contains(&BindEvent::OldFieldReleased { frame: lone.0 }));
    assert!(!arena.alive(lone), "旧字段帧计数归零释放（零其余引用）");
    // 查名未命中。
    let miss = ExpandedRow {
        name: "NoSuchButton".into(),
        event: None,
        field: Some(0x310),
        kind: "FRAME".into(),
        enable_gate: false,
        column_channel: false,
    };
    assert_eq!(
        bind_row(&mut domain, &mut arena, &miss, false),
        vec![BindEvent::NameMissed {
            name: "NoSuchButton".into()
        }]
    );
}

/// MM 全表执行（全 15 名在树；BattleNet 门代入）：14 字段域挂接
/// （RealmListContainer 临时柄不入字段）+ 8 事件对 + 2 使能形状。
#[test]
fn bind_main_menu_table_full() {
    let (mut arena, _) = arena_with_buttons();
    let mut domain = FieldDomain::new();
    let out = bind_table(&mut domain, &mut arena, &MAIN_MENU_TABLE, false);
    let attached = out
        .iter()
        .filter(|e| matches!(e, BindEvent::FieldAttached { .. }))
        .count();
    assert_eq!(attached, 14, "15 行中 RealmListContainer 为临时柄不入字段");
    assert_eq!(domain.bound_count(), 14);
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, BindEvent::EventRegistered { .. }))
            .count(),
        8
    );
    // 门行使能态：FUN_6f029ab0()==0 代入=false（BN 不可用）。
    assert!(out.contains(&BindEvent::EnableSet {
        name: "BattleNetButton".into(),
        enabled: false,
    }));
    assert!(out.contains(&BindEvent::EnableSet {
        name: "RealmButton".into(),
        enabled: false,
    }));
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, BindEvent::NameMissed { .. }))
            .count(),
        0
    );
}

/// 皮肤装载表 + intern（E-0163 ③：恰 2 条、值 0x64/0x65、NULL 终止后无项）。
#[test]
fn skin_table_and_intern() {
    let table = load_skin_table();
    assert_eq!(table, vec![("Hilighted", 0x64), ("Disabled", 0x65)]);
    let mut reg = SkinRegistry::new();
    reg.load();
    assert_eq!(reg.len(), 2);
    assert_eq!(reg.value_of("Hilighted"), Some(0x64));
    assert_eq!(reg.value_of("Disabled"), Some(0x65));
    // 同名重登记变值：旧柄释放形状。
    reg.intern("Hilighted", 0x66);
    assert_eq!(reg.value_of("Hilighted"), Some(0x66));
    assert_eq!(reg.released, vec!["Hilighted".to_string()]);
    assert_eq!(reg.len(), 2);
}
