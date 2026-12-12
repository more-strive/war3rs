use super::*;

/// 构造链事件序（TRefCnt→CObserver→CLayer→CFrame；E-0017 事实A）。
#[test]
fn ctor_chain_event_order() {
    let mut a = FrameArena::new();
    let root = a.frame_new(
        None,
        9,
        0x2a,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    assert_eq!(
        a.log,
        vec![
            FrameEvent::ObserverInit,
            FrameEvent::LayerInit {
                arg_a: 9,
                arg_b: 0x2a
            },
            FrameEvent::FrameInit {
                vt_main: targets::CFRAME_VT_MAIN,
                vt_sub: targets::CFRAME_VT_SUB
            },
        ]
    );
    assert_eq!(a.body(root).ctor_arg_a, 9);
    assert_eq!(a.body(root).ctor_arg_b, 0x2a);
}

/// 带父构造：SetParent 全序 + alpha 继承（父 +0x114 → 自身 face）。
#[test]
fn ctor_with_parent_inherits_alpha_and_refs() {
    let mut a = FrameArena::new();
    let p = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    a.log.clear();
    a.set_alpha(p, 0.75);
    a.log.clear();
    let c = a.frame_new(
        Some(p),
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    // 事件序（跳过 ctor 三段 ObserverInit/LayerInit/FrameInit）：
    // LayerTailSetParent → RefTransfer(父++) → SetParent → RefTransfer(子++)
    // → AddChild → AlphaInherited。
    let tail = &a.log[3..];
    assert!(matches!(tail[0], FrameEvent::LayerTailSetParent { .. }));
    assert!(matches!(tail[1], FrameEvent::RefTransfer { delta: 1, .. }));
    assert!(matches!(
        tail[2],
        FrameEvent::SetParent {
            new: Some(_),
            old: None,
            ..
        }
    ));
    assert!(matches!(tail[4], FrameEvent::AddChild { .. }));
    assert!(matches!(
        tail[5],
        FrameEvent::AlphaInherited {
            from: Some(_),
            value: 0.75,
        }
    ));
    assert_eq!(a.body(p).alpha(), 0.75);
    assert_eq!(a.body(c).alpha(), 0.75);
    assert_eq!(a.body(p).refcount, 1);
    assert_eq!(a.body(c).refcount, 1);
    // 运行时树：父的子链头插含 c；父指针 +0x20。
    assert_eq!(a.children(p), vec![c]);
    assert_eq!(a.parent(c), Some(p));
}

/// SetParent 换父：旧父 RemoveChild+计数--、新父计数++（TRefCnt 交接）。
#[test]
fn set_parent_retransfer() {
    let mut a = FrameArena::new();
    let p1 = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    let p2 = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    let c = a.frame_new(
        Some(p1),
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    a.log.clear();
    a.set_parent(c, Some(p2));
    assert!(matches!(
        a.log.iter().find(|e| matches!(e, FrameEvent::RemoveChild { .. })),
        Some(FrameEvent::RemoveChild { parent, child })
            if *parent == p1.0 && *child == c.0
    ));
    assert!(!a.alive(p1), "旧父计数归零释放");
    assert_eq!(a.children(p2), vec![c]);
    assert_eq!(a.body(p2).refcount, 1);
}

/// 引用计数归零 → 虚槽0 释放（帧消亡，句柄悬空）。
#[test]
fn refcount_zero_releases() {
    let mut a = FrameArena::new();
    let p = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    let c = a.frame_new(
        Some(p),
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    assert!(a.alive(c));
    // 释放父（其上子引用已随 set_parent 挂 1）：父计数 1→0 → ReleasedAtZero。
    assert!(a.ref_dec(p));
    assert!(!a.alive(p));
    assert!(matches!(a.log.last(), Some(FrameEvent::Destroyed { .. })));
    // 子仍存活（自身计数 1 来自 AddChild 交接）。
    assert!(a.alive(c));
}

/// SetAlpha：ε 门 + 子帧传播递归（E-0017 增补② FUN_6f0a26b0 语义）。
#[test]
fn set_alpha_gate_and_propagation() {
    let mut a = FrameArena::new();
    let root = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    let c1 = a.frame_new(
        Some(root),
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    let c2 = a.frame_new(
        Some(root),
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    a.set_alpha(root, 1.0);
    a.log.clear();
    // ε 内（< 2^-22）不动作。
    a.set_alpha(root, 1.0 + 1e-9);
    assert!(matches!(a.log[0], FrameEvent::AlphaGateBlocked { .. }));
    // 超门：设值 + 逐子传播（头插序 c2 先于 c1）。
    a.set_alpha(root, 0.25);
    let propagated: Vec<(u32, u32)> = a
        .log
        .iter()
        .filter_map(|e| match e {
            FrameEvent::AlphaPropagated { from, to } => Some((*from, *to)),
            _ => None,
        })
        .collect();
    assert_eq!(propagated, vec![(root.0, c2.0), (root.0, c1.0)]);
    assert_eq!(a.body(c1).alpha(), 0.25);
    assert_eq!(a.body(c2).alpha(), 0.25);
    assert!(!a.body(root).face.valid, "SetAlpha 清有效门（face+0x54=0）");
}

/// 名字查子帧：纯查未命中返 None；登记后命中（E-0163 ①定案语义；
/// 帧构造不自动登记——建入端调用方全景未证=E-0166 未决⑤）。
#[test]
fn find_child_pure_query() {
    let mut a = FrameArena::new();
    assert_eq!(a.find_child("Nope"), None);
    let f = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        Some("SinglePlayerButton"),
    );
    assert_eq!(
        a.find_child("SinglePlayerButton"),
        None,
        "未登记不命中（纯查不建入）"
    );
    a.register_child_name("SinglePlayerButton", f);
    assert_eq!(a.find_child("SinglePlayerButton"), Some(f));
    // 同名重登记（GetOrAdd 在位复用语义）。
    let g = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    a.register_child_name("SinglePlayerButton", g);
    assert_eq!(a.find_child("SinglePlayerButton"), Some(g));
}

/// 定义树→帧对象树：双层挂接（LAYERNODE 运行时树 / AUCHILDNODE 定义树）
/// 与 Layer 折叠。
#[test]
fn build_from_defs_two_layer_attach() {
    let defs = DefNode {
        fdf_kind: Some("FRAME".into()),
        tree_id: None,
        name: Some("MainMenuFrame".into()),
        children: vec![
            DefNode {
                fdf_kind: Some("SPRITE".into()),
                tree_id: None,
                name: Some("WarCraftIIILogo".into()),
                children: vec![],
            },
            DefNode {
                fdf_kind: None,
                tree_id: None, // Layer 折叠
                name: Some("ControlLayer".into()),
                children: vec![DefNode {
                    fdf_kind: Some("GLUETEXTBUTTON".into()),
                    tree_id: None,
                    name: Some("OptionsButton".into()),
                    children: vec![],
                }],
            },
        ],
    };
    let mut a = FrameArena::new();
    let root = a.build_from_defs(&defs);
    let logo = a.find_child("WarCraftIIILogo").unwrap();
    let button = a.find_child("OptionsButton").unwrap();
    // 运行时树：按钮父=根（Layer 折叠提升）。
    assert_eq!(a.parent(button), Some(root));
    assert_eq!(a.parent(logo), Some(root));
    // 定义树侧挂：根 +0x40 链头插序（后挂在前：按钮后挂 → 头位）。
    let def_children: Vec<u32> = a
        .body(root)
        .def_children
        .iter()
        .map(|n| n.child.0)
        .collect();
    assert_eq!(def_children, vec![button.0, logo.0]);
    // 类型串记录（工厂路由输入）。
    assert_eq!(a.body(button).fdf_kind.as_deref(), Some("GLUETEXTBUTTON"));
    assert_eq!(a.body(root).fdf_kind.as_deref(), Some("FRAME"));
}

/// 可见性 0x40 位父辈继承（父链含 8 位 → 子 flags_c |= flags_10|0x40）。
#[test]
fn visibility_bit_inheritance() {
    let mut a = FrameArena::new();
    let p = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    a.body_mut(p).flags_c = 8;
    let c = a.frame_new(
        Some(p),
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    a.body_mut(c).flags_10 = 0x2;
    // 触发再挂接继承（SetParent 路径）。
    let p2 = a.frame_new(
        None,
        0,
        0,
        targets::CFRAME_VT_MAIN,
        targets::CFRAME_VT_SUB,
        None,
    );
    a.body_mut(p2).flags_c = 8;
    a.set_parent(c, Some(p2));
    assert_eq!(a.body(c).flags_c & 0x40, 0x40);
    assert_eq!(a.body(c).flags_c & 0x2, 0x2);
}

/// CBattleNetGateways：装载序（注册表→bnserver→realms 无条件）与 VER 门。
#[test]
fn gateways_load_sequence_and_ver_gate() {
    // CMainMenu ctor 装配序模型：①注册表优先→②返回 0 才 bnserver→③realms 无条件。
    let mut gw = BattleNetGateways::default();
    let reg_ok = gw.load_registry(
        1001,
        &[GatewayEntry {
            address: "uswest.battle.net".into(),
            zone: 1,
            enu: "USEast".into(),
        }],
    );
    let bn_ok = !reg_ok;
    let _ = gw.load_ini(targets::SRC_BNSERVER, 1001, &[]);
    let realms_ok = gw.load_ini(
        targets::SRC_REALMS,
        1001,
        &[GatewayEntry {
            address: "localhost".into(),
            zone: 0,
            enu: "Local".into(),
        }],
    );
    assert!(reg_ok);
    assert!(
        !bn_ok,
        "注册表成功则跳过 bnserver INI（E-0017 事实C 装载序）"
    );
    assert!(realms_ok, "realms 无条件装载");
    assert_eq!(gw.bnserver.count, 1);
    assert_eq!(gw.realms.count, 1);
    // VER 门：< 1001 拒绝。
    let mut gw2 = BattleNetGateways::default();
    assert!(!gw2.load_registry(1000, &[]));
    assert!(!gw2.load_ini(targets::SRC_BNSERVER, 0x3e8, &[]));
    // 门通过边界：恰 0x3e9。
    let mut gw3 = BattleNetGateways::default();
    assert!(gw3.load_ini(targets::SRC_BNSERVER, targets::VER_GATE, &[]));
}
