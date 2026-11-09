//! input 域测试——自 input.rs 迁出（体量门禁刀：move_for 入列后主体
//! 破 800 硬上限；§4.1「测试随模块走」foo.rs + foo/tests.rs 先例）。

use super::*;
use crate::camera::Camera;
use crate::scene::{MarkerKind, Renderer};
use crate::terrain::BakeOptions;
use w3formats::w3e::{Terrain, TilePoint};
use w3proto::{
    ClientView, Destructables, DestructibleEntry, EntityKind, EntityState, GroundItemEntry,
    GroundItems, ServerMsg, Snapshot,
};

const VP: [f32; 2] = [1280.0, 720.0];

fn terrain() -> Terrain {
    // 32 地块 = 4096 世界单位，够测边界
    let n = 33usize;
    let cells = vec![
        TilePoint {
            ground_height: 0x2000,
            water_raw: 0,
            texture_flags: 0,
            variations: 0,
            layer_cliff: 0,
        };
        n * n
    ];
    Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt"],
        cliff_tilesets: vec![],
        width: n,
        height: n,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    }
}

fn ent(id: u32, kind: EntityKind, team: u8, x: i16, y: i16) -> EntityState {
    EntityState {
        id,
        kind,
        team,
        x,
        y,
        hp: 100,
        max_hp: 100,
        mana: 0,
        max_mana: 0,
        ghost: false,
        illusion: false,
        action: Default::default(),
        facing: 255,
    }
}

/// 相机居中在（2048,2048）、缩放 1.0 → 屏幕中心就是地图中心，坐标好算
fn scene(ents: Vec<EntityState>) -> Scene {
    let mut r = Renderer::new(
        &terrain(),
        VP,
        BakeOptions {
            px_per_tile: 2,
            shading: false,
        },
    );
    r.camera = Camera::new([2048.0, 2048.0], 1.0);
    r.me = Some(0);
    r.hero = Some(1);
    let mut v = ClientView::new();
    v.apply(&ServerMsg::Snapshot(Snapshot {
        tick: 1,
        entities: ents,
        events: vec![],
    }));
    r.update(&v, 0.0)
}

/// 带一件地面物品（G4 交互腿）的场景变体：物品落在地图中心
fn scene_with_ground_item() -> Scene {
    let mut r = Renderer::new(
        &terrain(),
        VP,
        BakeOptions {
            px_per_tile: 2,
            shading: false,
        },
    );
    r.camera = Camera::new([2048.0, 2048.0], 1.0);
    r.me = Some(0);
    r.hero = Some(1);
    let mut v = ClientView::new();
    v.apply(&ServerMsg::Snapshot(Snapshot {
        tick: 1,
        entities: vec![ent(1, EntityKind::Hero, 0, 400, 400)],
        events: vec![],
    }));
    v.apply(&ServerMsg::GroundItems(GroundItems {
        entries: vec![GroundItemEntry {
            id: 90_017,
            code: i32::from_be_bytes(*b"rde1"),
            x: 2048,
            y: 2048,
        }],
    }));
    r.update(&v, 0.0)
}

/// 视口中心（相机居中地图中心、缩放 1：即地图中心的屏幕位）
fn screen_center() -> [f32; 2] {
    [VP[0] / 2.0, VP[1] / 2.0]
}

fn screen_of(s: &Scene, id: EntityId) -> [f32; 2] {
    s.entity(id).expect("实体应当在视野内").screen
}

#[test]
fn clicking_center_of_unit_selects_it() {
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048)]);
    assert_eq!(select(&s, screen_of(&s, 1)), Some(1));
}

#[test]
fn clicking_empty_ground_selects_nothing() {
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048)]);
    // 右上角空地（远离唯一的单位）
    assert_eq!(select(&s, [VP[0] - 5.0, 5.0]), None);
}

#[test]
fn overlapping_units_pick_the_southmost_then_highest_id() {
    // 两个单位同屏重叠：南边（y 小）后画，压在上面，应当优先命中
    let s = scene(vec![
        ent(1, EntityKind::Hero, 0, 2048, 2048),
        ent(2, EntityKind::Hero, 1, 2048, 2048),
    ]);
    let p = screen_of(&s, 1);
    assert_eq!(select(&s, p), Some(2), "同位置时 id 大的后画，应命中它");
    // 北边那个挪开一点，让它的圆心露出来
    let s = scene(vec![
        ent(1, EntityKind::Hero, 0, 2048, 2100),
        ent(2, EntityKind::Hero, 1, 2048, 2000),
    ]);
    assert_eq!(select(&s, screen_of(&s, 1)), Some(1));
    assert_eq!(select(&s, screen_of(&s, 2)), Some(2));
}

#[test]
fn right_click_on_enemy_issues_attack() {
    let s = scene(vec![
        ent(1, EntityKind::Hero, 0, 2048, 2048),
        ent(2, EntityKind::Hero, 1, 2200, 2048),
    ]);
    let o = command(&s, screen_of(&s, 2), Some(1));
    assert_eq!(o, Some(Order::Attack { unit: 1, target: 2 }));
}

#[test]
fn right_click_on_ground_issues_move_to_that_world_point() {
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048)]);
    // 屏幕中心 = 世界中心（相机 1:1）
    let o = command(&s, [VP[0] * 0.5, VP[1] * 0.5], Some(1));
    match o {
        Some(Order::Move { unit, x, y }) => {
            assert_eq!(unit, 1);
            assert!((x as i32 - 2048).abs() <= 1, "x={x}");
            assert!((y as i32 - 2048).abs() <= 1, "y={y}");
        }
        other => panic!("应当是移动命令：{other:?}"),
    }
}

#[test]
fn right_click_on_own_unit_is_a_move_not_attack() {
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048)]);
    let o = command(&s, screen_of(&s, 1), Some(1));
    assert!(matches!(o, Some(Order::Move { .. })), "{o:?}");
}

#[test]
fn right_click_on_ghost_enemy_is_a_move() {
    // 残影不在战场上：点它应当走过去（去看看），而不是对一段记忆发起攻击
    let mut foe = ent(2, EntityKind::Ancient, 1, 2200, 2048);
    foe.ghost = true;
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048), foe]);
    let at = screen_of(&s, 2);
    assert_eq!(select(&s, at), None, "左键也选不中残影");
    match command(&s, at, Some(1)) {
        Some(Order::Move { unit, x, y }) => {
            assert_eq!(unit, 1);
            assert!((x as i32 - 2200).abs() <= 1, "x={x}");
            assert!((y as i32 - 2048).abs() <= 1, "y={y}");
        }
        other => panic!("点残影应是移动到该处：{other:?}"),
    }
}

#[test]
fn spectator_without_hero_issues_nothing() {
    let s = scene(vec![ent(2, EntityKind::Hero, 1, 2048, 2048)]);
    assert_eq!(command(&s, [VP[0] * 0.5, VP[1] * 0.5], None), None);
}

#[test]
fn move_target_is_clamped_inside_map_exclusive_edge() {
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048)]);
    // 点在地图左下角之外的像素：世界坐标会夹到 min + inset
    let o = command(&s, [0.0, VP[1]], Some(1)).expect("应当仍能下发");
    match o {
        Order::Move { x, y, .. } => {
            let b = s.terrain.bounds;
            assert!((x as f32) >= b.min[0] + EDGE_INSET - 1.0);
            assert!((y as f32) >= b.min[1] + EDGE_INSET - 1.0);
            assert!((x as f32) < b.max[0], "右边界是开区间，不能落在 max 上");
            assert!((y as f32) < b.max[1]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn click_outside_viewport_is_ignored() {
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048)]);
    assert_eq!(command(&s, [-5.0, 100.0], Some(1)), None);
    assert!(marker_point(
        &s,
        &Order::Move {
            unit: 1,
            x: 1,
            y: 1
        }
    )
    .is_some());
}

#[test]
fn stop_targets_hero_only() {
    assert_eq!(stop(Some(4)), Some(Order::Stop { unit: 4 }));
    assert_eq!(stop(None), None);
}

#[test]
fn marker_follows_the_ordered_target() {
    let s = scene(vec![
        ent(1, EntityKind::Hero, 0, 2048, 2048),
        ent(2, EntityKind::Hero, 1, 2200, 2100),
    ]);
    let p = marker_point(&s, &Order::Attack { unit: 1, target: 2 }).unwrap();
    assert_eq!(p, [2200.0, 2100.0]);
    let _ = MarkerKind::Attack;
}

/// A 键攻击移动：地面点 → 姿态令（量化坐标）；不挑目标（点敌身上也给
/// 落点令——姿态令不是目标令）；视口外 None（不发注定越界的令）
#[test]
fn attack_move_command_targets_ground_only() {
    let foe = ent(5, EntityKind::Melee, 1, 2100, 2048);
    let s = scene(vec![ent(1, EntityKind::Hero, 0, 2048, 2048), foe]);
    // 空地：落点令（量化坐标与 Move 同格）
    let ground = attack_move_command(&s, screen_center(), s.hero).expect("空地应有姿态令");
    assert!(matches!(ground, Order::AttackMove { .. }));
    // 点在敌人正中：仍是落点令（不转定点攻击）
    let on_enemy = attack_move_command(&s, screen_of(&s, 5), s.hero).expect("敌身上也给令");
    assert!(
        matches!(on_enemy, Order::AttackMove { .. }),
        "A-点击是姿态令，不挑目标"
    );
    // 视口外：None；观战（无英雄）：None
    assert!(attack_move_command(&s, [VP[0] + 10.0, 10.0], s.hero).is_none());
    assert!(attack_move_command(&s, screen_center(), None).is_none());
    // 落点标记：姿态令画在目的地（Attack 色）
    let world = marker_point(&s, &ground).expect("落点应可画");
    let _ = world;
}

/// 施法/用物品布防落令（真人操作链）：Point 形给量化落点、Unit 形
/// 只认点中的单位（点空地不落令）、无英雄（观战）不发
#[test]
fn cast_range_query_ability_direct_item_via_panel() {
    // 技能：直接 (code, level)——布防自带
    let arm = CastArm::Ability {
        code: 0x4142_4344,
        level: 2,
        shape: CastShape::Point,
    };
    assert_eq!(
        cast_range_query(&arm, None),
        Some((CastQuery::Ability(0x4142_4344), 2))
    );
    // 物品：槽位经运行时面板解析 4CC、恒级 1（物品技能无逐级）
    let panel = w3proto::HeroPanel {
        hero: 1,
        skill_points: 0,
        abilities: vec![],
        items: vec![(3, 0x4930_3037, 1)], // 槽 3 = I007
        stats: (0, 0, 0),
        mana_costs: vec![],
        // 尾追四件（333 数据半边）：本测只关心既有字段——默认 0 档
        ..Default::default()
    };
    let arm = CastArm::Item {
        slot: 3,
        shape: CastShape::Point,
    };
    assert_eq!(
        cast_range_query(&arm, Some(&panel)),
        Some((CastQuery::Item(0x4930_3037), 1))
    );
    // 槽空/无面板 = 无查询（窗口侧不画圈）
    assert_eq!(cast_range_query(&arm, None), None);
    let arm = CastArm::Item {
        slot: 5,
        shape: CastShape::Point,
    };
    assert_eq!(cast_range_query(&arm, Some(&panel)), None);
    // 布防形态位（W3 瞄准分流依据）
    assert_eq!(arm.shape(), CastShape::Point);
}

#[test]
fn cast_command_shapes_point_and_unit() {
    let s = scene(vec![
        ent(1, EntityKind::Hero, 0, 2048, 2048),
        ent(5, EntityKind::Melee, 1, 2100, 2048),
    ]);
    // Point 形（技能）：落点令（target=0 + 量化点）
    let arm = CastArm::Ability {
        code: 0x4142_4344,
        level: 2,
        shape: CastShape::Point,
    };
    let o = cast_command(&s, screen_center(), s.hero, &arm).expect("点形应落令");
    match o {
        Order::Cast {
            unit,
            ability,
            level,
            target,
            ..
        } => {
            assert_eq!(unit, 1);
            assert_eq!(ability, 0x41424344);
            assert_eq!(level, 2);
            assert_eq!(target, 0, "点形式 target 哨兵 0");
        }
        other => panic!("点形应为 Cast：{other:?}"),
    }
    // Unit 形：点中敌单位 → 目标令（x/y 不参与）；点空地 → None（布防保持）
    let arm_u = CastArm::Ability {
        code: 0x4142_4344,
        level: 1,
        shape: CastShape::Unit,
    };
    match cast_command(&s, screen_of(&s, 5), s.hero, &arm_u).expect("点中单位应落令") {
        Order::Cast { target, x, y, .. } => {
            assert_eq!(target, 5);
            assert_eq!((x, y), (0, 0), "目标形式坐标不参与");
        }
        other => panic!("应为 Cast：{other:?}"),
    }
    assert!(
        cast_command(&s, [140.0, 360.0], s.hero, &arm_u).is_none(),
        "Unit 形点空地不落令（布防保持）——屏幕中心是英雄自己（可自施法）"
    );
    // 物品令：同一布防机制只换 Order 形（槽位替代技能/等级）
    let arm_i = CastArm::Item {
        slot: 3,
        shape: CastShape::Point,
    };
    match cast_command(&s, screen_center(), s.hero, &arm_i).expect("物品点形应落令") {
        Order::UseItem {
            unit, slot, target, ..
        } => {
            assert_eq!(unit, 1);
            assert_eq!(slot, 3);
            assert_eq!(target, 0);
        }
        other => panic!("应为 UseItem：{other:?}"),
    }
    // 观战无英雄：一律不发
    assert!(cast_command(&s, screen_center(), None, &arm).is_none());
    // 视口外点形：None（不把越界令发出去）
    assert!(cast_command(&s, [VP[0] + 10.0, 10.0], s.hero, &arm).is_none());
    // 落点标记：UseItem 目标形式落在目标身上（与 Cast 同规）
    let m = marker_point(
        &s,
        &Order::UseItem {
            unit: 1,
            slot: 0,
            target: 5,
            x: 0,
            y: 0,
        },
    )
    .expect("目标形式标记可画");
    assert_eq!(m, [2100.0, 2048.0]);
}

/// HUD 热键位 → 布防（真人操作链）：技能位取面板册序、空位不布防、
/// 物品按稀疏槽取、探针缺席降级点目标
#[test]
fn arm_hud_key_resolves_panel_slots() {
    use w3proto::HeroPanel;
    let panel = HeroPanel {
        hero: 1,
        skill_points: 1,
        // Q 位已学 2 级、W 位未学（0）、E 位无技能
        abilities: vec![(0x4142_4344, 2), (0, 0)],
        // 槽 1 有物（充能 2）、槽 0 空
        items: vec![(1, 0x64757374, 2)],
        stats: (18, 24, 15),
        mana_costs: vec![],
        // 尾追四件（333 数据半边）：本测只关心既有字段——默认 0 档
        ..Default::default()
    };
    // Q：带面板等级 + 探针形态
    let probe_unit: CastShapeProbe = std::sync::Arc::new(|q| match q {
        CastQuery::Ability(0x4142_4344) => Some(CastShape::Unit),
        _ => None,
    });
    assert_eq!(
        arm_hud_key(&panel, Some(&probe_unit), HudKey::Ability(0)),
        Some(CastArm::Ability {
            code: 0x41424344,
            level: 2,
            shape: CastShape::Unit,
        })
    );
    // 探针缺席 → 点目标降级（服务端语义闸兜底）
    assert_eq!(
        arm_hud_key(&panel, None, HudKey::Ability(0)),
        Some(CastArm::Ability {
            code: 0x41424344,
            level: 2,
            shape: CastShape::Point,
        })
    );
    // 未学（code 0）/ 无技能（册外位）：如实不布防
    assert_eq!(arm_hud_key(&panel, None, HudKey::Ability(1)), None);
    assert_eq!(arm_hud_key(&panel, None, HudKey::Ability(2)), None);
    // 物品按稀疏槽取：槽 1 有物、槽 0 空
    assert_eq!(
        arm_hud_key(&panel, None, HudKey::Item(1)),
        Some(CastArm::Item {
            slot: 1,
            shape: CastShape::Point,
        })
    );
    assert_eq!(arm_hud_key(&panel, None, HudKey::Item(0)), None);
}

/// 拖拽松手三态裁决（S6-W3 客户端半边）：另一物品格=换位/世界=
/// 丢弃/同格与非物品面板区=取消（手滑保护）。单位源=面板 hero
#[test]
fn item_drag_release_three_states() {
    use w3proto::HeroPanel;
    let panel = HeroPanel {
        hero: 7,
        skill_points: 0,
        abilities: vec![],
        items: vec![(1, 0x6475_7374, 2), (3, 0x676F_6C64, 0)],
        stats: (0, 0, 0),
        mana_costs: vec![],
        // 尾追四件（333 数据半边）：本测只关心既有字段——默认 0 档
        ..Default::default()
    };
    let drag = ItemDrag {
        slot: 1,
        from: [0.0, 0.0],
    };
    // 另一物品格：换位（a=拖起槽，b=落格；一空=移动由引擎语义面收）
    assert_eq!(
        item_drag_release(&panel, drag, ReleaseHit::ItemSlot(3)),
        Some(Order::SwapItemSlots {
            unit: 7,
            a: 1,
            b: 3
        })
    );
    // 拖回原格：取消
    assert_eq!(
        item_drag_release(&panel, drag, ReleaseHit::ItemSlot(1)),
        None
    );
    // 世界区：丢弃（坐标=单位位由引擎记账——令不带坐标）
    assert_eq!(
        item_drag_release(&panel, drag, ReleaseHit::World),
        Some(Order::DropItem { unit: 7, slot: 1 })
    );
    // 非物品面板区（技能格/小地图/商店）：取消——手滑保护
    assert_eq!(
        item_drag_release(&panel, drag, ReleaseHit::OtherPanel),
        None
    );
}

/// HUD 热键位 → 学技能令（真人操作链第二刀）：册序位、空位/无余量
/// 不发、物品格无学习语义
#[test]
fn learn_hud_key_gates_on_points_and_slot() {
    use w3proto::HeroPanel;
    let mut panel = HeroPanel {
        hero: 1,
        skill_points: 2,
        abilities: vec![(0x4142_4344, 2), (0, 0)],
        items: vec![(1, 0x64757374, 2)],
        stats: (18, 24, 15),
        mana_costs: vec![],
        // 尾追四件（333 数据半边）：本测只关心既有字段——默认 0 档
        ..Default::default()
    };
    // Q 位有技 + 有余量：成令（面板英雄为主令单位）
    assert_eq!(
        learn_hud_key(&panel, HudKey::Ability(0)),
        Some(Order::LearnSkill {
            unit: 1,
            ability: 0x41424344,
        })
    );
    // 未学位（code 0）/ 册外位：None
    assert_eq!(learn_hud_key(&panel, HudKey::Ability(1)), None);
    assert_eq!(learn_hud_key(&panel, HudKey::Ability(2)), None);
    // 物品格：无学习语义
    assert_eq!(learn_hud_key(&panel, HudKey::Item(1)), None);
    // 余量耗尽：技能位再按也不发（引擎侧最终闸的提示级前置）
    panel.skill_points = 0;
    assert_eq!(learn_hud_key(&panel, HudKey::Ability(0)), None);
}

/// 地面物品命中（G4 交互腿）：右键点物品 → [Move 到物品位,
/// Queued(PickupItem)] 批——走触拾取零新机制（Shift 队列既有路：
/// 到达拍弹栈转旁路，engine_pickup_item 射程闸在位即成）
#[test]
fn right_click_on_ground_item_dispatches_move_then_queued_pickup() {
    let s = scene_with_ground_item();
    let g = s.ground_item_at(screen_center()).expect("中心应有物品");
    let batch = command_for(&s, screen_center(), &[1]);
    assert_eq!(batch.len(), 2, "Move + Queued 拾取");
    assert_eq!(
        batch[0],
        Order::Move {
            unit: 1,
            x: 2048,
            y: 2048
        }
    );
    let Order::Queued { len, buf } = &batch[1] else {
        panic!("第二令应排队拾取");
    };
    let inner = Order::decode(&buf[..*len as usize]).unwrap().0;
    assert_eq!(
        inner,
        Order::PickupItem {
            unit: 1,
            item: g.id
        }
    );
}

/// 空地右键（无物品命中）保持 Move 单令——地面臂不劫持常规移动
#[test]
fn right_click_on_empty_ground_stays_plain_move() {
    let s = scene_with_ground_item();
    let far = screen_center();
    let batch = command_for(&s, [far[0] + 300.0, far[1]], &[1]);
    assert_eq!(batch.len(), 1, "空地仅 Move");
    assert!(matches!(batch[0], Order::Move { .. }));
}

// ── 客户端点树（G2 余量·点树输入腿，347 之后杀树链的最后一段客户端面）──

/// 带一棵树的场景变体：树落在相机中心（at_center 决定压在中心还是偏移）
fn scene_with_tree(ents: Vec<EntityState>, alive: bool, at_center: bool) -> Scene {
    let mut r = Renderer::new(
        &terrain(),
        VP,
        BakeOptions {
            px_per_tile: 2,
            shading: false,
        },
    );
    r.camera = Camera::new([2048.0, 2048.0], 1.0);
    r.me = Some(0);
    r.hero = Some(1);
    let mut v = ClientView::new();
    v.apply(&ServerMsg::Snapshot(Snapshot {
        tick: 1,
        entities: ents,
        events: vec![],
    }));
    // 树 id 1533 = 真图 DotA 树族 id 段样例（下行静态册同一 id 空间）
    v.apply(&ServerMsg::Destructables(Destructables {
        entries: vec![DestructibleEntry {
            id: 1533,
            kind: i32::from_be_bytes(*b"ATtr"),
            variation: 0,
            x: if at_center { 2048 } else { 1848 },
            y: 2048,
            z: 0,
            hp: 100,
            alive,
        }],
    }));
    r.update(&v, 0.0)
}

/// 右键点树 → `Order::AttackTree`（原版伐木同径：点哪儿砍哪儿）
#[test]
fn right_click_on_tree_dispatches_attack_tree() {
    let s = scene_with_tree(vec![ent(1, EntityKind::Hero, 0, 400, 400)], true, true);
    let o = command(&s, screen_center(), Some(1)).expect("点树应有令");
    assert_eq!(
        o,
        Order::AttackTree {
            unit: 1,
            destructible: 1533
        }
    );
}

/// 树上压着敌单位 → 攻击单位优先（树不是遮挡脸：点谁打谁）
#[test]
fn enemy_unit_on_tree_cell_wins_over_tree() {
    let s = scene_with_tree(
        vec![
            ent(1, EntityKind::Hero, 0, 400, 400),
            ent(2, EntityKind::Hero, 3, 2048, 2048),
        ],
        true,
        true,
    );
    let o = command(&s, screen_center(), Some(1)).expect("应有令");
    assert_eq!(o, Order::Attack { unit: 1, target: 2 });
}

/// 树上压着**友军**（自己的兵）→ 走过去，不改写成挥树（点树守卫）
#[test]
fn friendly_unit_on_tree_cell_keeps_plain_move() {
    let s = scene_with_tree(
        vec![
            ent(1, EntityKind::Hero, 0, 400, 400),
            ent(3, EntityKind::Melee, 0, 2048, 2048),
        ],
        true,
        true,
    );
    let o = command(&s, screen_center(), Some(1)).expect("应有令");
    assert!(
        matches!(o, Order::Move { unit: 1, .. }),
        "友军点击应退化为移动，实测 {o:?}"
    );
}

/// 死树不可点：同一位置按空地处理（Move）——死树在场景里本就不入表
#[test]
fn dead_tree_is_empty_ground() {
    let s = scene_with_tree(vec![ent(1, EntityKind::Hero, 0, 400, 400)], false, true);
    assert!(s.destructibles.is_empty(), "死树不入可点表");
    assert!(s.destructible_at(screen_center()).is_none());
    let o = command(&s, screen_center(), Some(1)).expect("应有令");
    assert_eq!(
        o,
        Order::Move {
            unit: 1,
            x: 2048,
            y: 2048
        }
    );
}

/// 多选右键点树 → 全体 AttackTree 批（与攻击单位同形，一条 TCP 带全批）
#[test]
fn multi_select_attacks_tree_as_a_batch() {
    let s = scene_with_tree(vec![ent(1, EntityKind::Hero, 0, 400, 400)], true, true);
    let batch = command_for(&s, screen_center(), &[1, 4]);
    assert_eq!(
        batch,
        vec![
            Order::AttackTree {
                unit: 1,
                destructible: 1533
            },
            Order::AttackTree {
                unit: 4,
                destructible: 1533
            }
        ]
    );
}

/// 地面物品优先于树：物品贴树根摆放时点物品仍走拾取链（树体积大会吞点，
/// 故树臂排最后——见 command_for 优先级注释）
#[test]
fn ground_item_wins_over_tree() {
    let mut s = scene_with_tree(vec![ent(1, EntityKind::Hero, 0, 400, 400)], true, true);
    // 手工塞一件与树同屏位的物品（等价 ClientView 两表同点到达）
    s.ground_items.push(crate::scene::GroundItem {
        id: 90_017,
        code: i32::from_be_bytes(*b"rde1"),
        world: [2048.0, 2048.0],
        screen: screen_center(),
    });
    let batch = command_for(&s, screen_center(), &[1]);
    assert_eq!(batch.len(), 2, "Move + Queued 拾取，不是单条杀树令");
    assert_eq!(
        batch[0],
        Order::Move {
            unit: 1,
            x: 2048,
            y: 2048
        }
    );
}

/// A 键（attack-move 布防）点树仍是行军姿态——**不**劫持成定点杀树
/// （RTS 惯例：A-点击给的是布防落点，树是途中障碍不是目标令）
#[test]
fn attack_move_keeps_posture_on_tree_cell() {
    let s = scene_with_tree(vec![ent(1, EntityKind::Hero, 0, 400, 400)], true, true);
    let o = attack_move_command(&s, screen_center(), Some(1)).expect("应有令");
    assert_eq!(
        o,
        Order::AttackMove {
            unit: 1,
            x: 2048,
            y: 2048
        }
    );
}

/// 落点反馈：杀树令的涟漪落在树身上（347 之前该臂恒 None——场景里没有
/// 破坏物实体；本刀标记层入 Scene 后补上）
#[test]
fn attack_tree_marker_point_is_tree_world() {
    let s = scene_with_tree(vec![ent(1, EntityKind::Hero, 0, 400, 400)], true, false);
    let p = marker_point(
        &s,
        &Order::AttackTree {
            unit: 1,
            destructible: 1533,
        },
    )
    .expect("树在场景中应有落点");
    assert_eq!(p, [1848.0, 2048.0]);
    // 树上行前那拍已倒（id 不在表）：无落点，不画涟漪
    assert!(marker_point(
        &s,
        &Order::AttackTree {
            unit: 1,
            destructible: 9_999
        }
    )
    .is_none());
}
