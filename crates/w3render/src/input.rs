//! 输入语义：鼠标点在哪里 → 选中谁 / 发什么命令。
//!
//! # 为什么单独一层
//!
//! 点选判定是**纯几何**，放进 Bevy 系统里就只能靠人拿着鼠标试。放在这里，
//! `cargo test` 就能回答"点在两个重叠单位之间会选中哪个""点地图边缘会不会
//! 发出越界命令"这类问题——而这些恰好是输入层最容易出错的地方。
//!
//! # 与服务器权限的关系
//!
//! 本层**不做权限判定**，它只把玩家意图翻译成 [`Order`]；能不能执行由服务端
//! （`w3server::Match::submit_seq`）说了算，被拒会以
//! [`w3proto::ServerMsg::Rejected`] 回来。这里唯一做的"拦截"是
//! **不把注定被拒的点击发出去**（点自己、观战没有英雄、点到地图外），
//! 因为那些不是网络问题、不需要绕一圈才告诉玩家。

use w3proto::{quant, EntityId, Order};

use crate::scene::Scene;

/// 点选容差（屏幕像素）。远视角下一个英雄只有 10~20 px，
/// 没有这点余量就得像素级对准，手感会很糟
pub const PICK_SLOP: f32 = 3.0;

/// 移动目标离地图边界的最小距离（世界单位）。
///
/// 不是美感问题：模拟层的 `arena.contains` 是**左闭右开**，
/// 正好点在 `max` 上会被判越界——玩家看到的是"点了地图角，兵不动"。
const EDGE_INSET: f32 = 1.0;

/// 左键：点中谁就选谁，点空地清空选择。
///
/// 选中**不限于自己的单位**：看敌方英雄的血量/位置是 RTS 的基本操作。
/// 能不能指挥是另一回事（[`command`] 只对自己的英雄发命令）。
pub fn select(scene: &Scene, screen: [f32; 2]) -> Option<EntityId> {
    scene.pick(screen)
}

/// 右键：点敌人 → 攻击；点空地/友军 → 移动到那里。
///
/// `hero` 是自己唯一能指挥的实体（Welcome 里给的）。`None` 时**不发任何命令**：
/// 观战者没有指挥权，本地凭感觉发一条出去只会换来一条 reject。
pub fn command(scene: &Scene, screen: [f32; 2], hero: Option<EntityId>) -> Option<Order> {
    let unit = hero?;
    // 点中的若是敌方单位，就攻击它；否则走到点击处。
    // 友军不"跟随"而是走到它的位置：v0 没有跟随语义，硬造一个
    // 反而会让玩家的预期（右键友军 = 走过去）落空。
    if let Some(target) = scene.pick(screen) {
        if target != unit && scene.is_enemy_of_me(target) {
            return Some(Order::Attack { unit, target });
        }
    }
    let world = order_point(scene, screen)?;
    Some(Order::Move {
        unit,
        x: quant::encode_pos(world[0]),
        y: quant::encode_pos(world[1]),
    })
}

/// A 键攻击移动（布防后左键落点）：不论落点是敌是友是空地，一律
/// "走到那里 + 途中自动索敌交战"（姿态令）。点在敌单位上也不转定点
/// 攻击——RTS 惯例：A-点击给的是行军姿态，不是目标令
pub fn attack_move_command(
    scene: &Scene,
    screen: [f32; 2],
    hero: Option<EntityId>,
) -> Option<Order> {
    let unit = hero?;
    let world = order_point(scene, screen)?;
    Some(Order::AttackMove {
        unit,
        x: quant::encode_pos(world[0]),
        y: quant::encode_pos(world[1]),
    })
}

/// 停止命令（热键）。位置类命令之外，唯一需要热键的操作。
pub fn stop(hero: Option<EntityId>) -> Option<Order> {
    Some(Order::Stop { unit: hero? })
}

/// 屏幕点 → 可以安全下发的世界坐标：夹进地图内、留出左闭右开的边界余量。
/// 点在导航栏/地图外时返回 `None`（不把越界命令发出去）。
pub fn order_point(scene: &Scene, screen: [f32; 2]) -> Option<[f32; 2]> {
    let b = scene.terrain.bounds;
    if screen[0] < 0.0
        || screen[1] < 0.0
        || screen[0] > scene.viewport[0]
        || screen[1] > scene.viewport[1]
    {
        return None;
    }
    let w = scene.camera.screen_to_world(screen, scene.viewport);
    let lo = [b.min[0] + EDGE_INSET, b.min[1] + EDGE_INSET];
    let hi = [b.max[0] - EDGE_INSET, b.max[1] - EDGE_INSET];
    Some([w[0].clamp(lo[0], hi[0]), w[1].clamp(lo[1], hi[1])])
}

/// 命令的落点（画反馈标记用）。攻击落在目标身上，移动落在目的地。
pub fn marker_point(scene: &Scene, order: &Order) -> Option<[f32; 2]> {
    match *order {
        Order::Move { x, y, .. } | Order::AttackMove { x, y, .. } => {
            Some([quant::decode_pos(x), quant::decode_pos(y)])
        }
        Order::Attack { target, .. } => scene.entity(target).map(|s| s.world),
        Order::Stop { unit } => scene.entity(unit).map(|s| s.world),
        // 目标施法：标记落在目标身上；点施法：落在点击处（与攻击/移动同规）
        Order::Cast { target, .. } if target != 0 => scene.entity(target).map(|s| s.world),
        Order::Cast { x, y, .. } => Some([quant::decode_pos(x), quant::decode_pos(y)]),
        // 购物（3.4 购买链）：反馈标记落在商店身上
        Order::BuyItem { shop, .. } => scene.entity(shop).map(|s| s.world),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Camera;
    use crate::scene::{MarkerKind, Renderer};
    use crate::terrain::BakeOptions;
    use w3formats::w3e::{Terrain, TilePoint};
    use w3proto::{ClientView, EntityKind, EntityState, ServerMsg, Snapshot};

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
}
