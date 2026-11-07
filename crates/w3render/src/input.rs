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

/// 右键对一组单位发令（S6-W1 多选发令）：点敌 → 全体攻击同一目标；
/// 点地/友军 → 全体移动到同一落点。空组空批（观战右键照旧无声）。
/// 单目标判定（pick/敌我）只做一次、全体共享——与 [`command`] 同一
/// 判定语义，只是受令面从 hero 扩到选择集合
pub fn command_for(scene: &Scene, screen: [f32; 2], units: &[EntityId]) -> Vec<Order> {
    if units.is_empty() {
        return Vec::new();
    }
    if let Some(target) = scene.pick(screen) {
        if !units.contains(&target) && scene.is_enemy_of_me(target) {
            return units
                .iter()
                .map(|&u| Order::Attack { unit: u, target })
                .collect();
        }
    }
    let Some(world) = order_point(scene, screen) else {
        return Vec::new();
    };
    let (x, y) = (quant::encode_pos(world[0]), quant::encode_pos(world[1]));
    units
        .iter()
        .map(|&u| Order::Move { unit: u, x, y })
        .collect()
}

/// A-点击对一组单位发攻击移动（多选发令的布防落点臂）
pub fn attack_move_for(scene: &Scene, screen: [f32; 2], units: &[EntityId]) -> Vec<Order> {
    let Some(world) = order_point(scene, screen) else {
        return Vec::new();
    };
    let (x, y) = (quant::encode_pos(world[0]), quant::encode_pos(world[1]));
    units
        .iter()
        .map(|&u| Order::AttackMove { unit: u, x, y })
        .collect()
}

/// 停止对一组单位发令（空格的多选形态）
pub fn stop_for(units: &[EntityId]) -> Vec<Order> {
    units.iter().map(|&u| Order::Stop { unit: u }).collect()
}

/// 瞄准形态的查询面（真人操作链）。放 crate 级（非 window 特性门后）：
/// 宿主（w3cli）在无 window 的 lib 构建里也要拼探针类型——与 art.rs
/// `HudIconProbe` 直拼底层类型同一纪律
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastQuery {
    /// 技能 4CC 直查
    Ability(i32),
    /// 物品 4CC（宿主解析「物品首技能」再判——与引擎 UnitUseItem 同径）
    Item(i32),
}

/// 施法/用物品的瞄准形态（真人操作链）。
///
/// 只分两形是**数据诚实**的选择：单位目标 = targets 有单位分类位（objdata
/// 可判）；点/无目标在 SLK 里无区分列，v1 合并为 `Point`——无目标技点
/// 自己脚下即自身施法（落点=施法者位置 → 射程恒过，与 war3 的无目标令
/// 带自身坐标同构）。按 order id 分类点/无目标记余量
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastShape {
    /// 单位目标（风暴之锤类）：下一次左键点中的单位才落令
    Unit,
    /// 点目标（暴风雪类；无目标技点自己）：下一次左键的夹边落点
    Point,
}

/// 布防中的一次施法/用物品（QWER/1-6 热键产生，下一次左键落令）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastArm {
    /// 技能令：`level` 取英雄面板下发值（服务端从技能册重算，字段不可信）
    Ability {
        code: i32,
        level: u8,
        shape: CastShape,
    },
    /// 物品令：只报槽位——服务器从权威背包解析物品 4CC（不可伪造）
    Item { slot: u8, shape: CastShape },
}

impl CastArm {
    /// 布防的瞄准形态（技能/物品共用形状位——W3 瞄准指示按形态分流）
    pub fn shape(&self) -> CastShape {
        match self {
            CastArm::Ability { shape, .. } | CastArm::Item { slot: _, shape } => *shape,
        }
    }
}

/// 瞄准形态探针：宿主（w3cli 的 objdata 面）注入，w3render 保持无目录
/// 依赖。返回 `None` = 无目录数据 → 调用方降级为点目标（服务端语义闸
/// 兜底）。放 crate 级（非 window 特性门后）：宿主在无 window 的 lib
/// 构建里也要拼探针类型（art.rs `HudIconProbe` 直拼同型别名同一纪律）
pub type CastShapeProbe = std::sync::Arc<dyn Fn(CastQuery) -> Option<CastShape> + Send + Sync>;

/// AoE 范围探针（S6-W3 施法瞄准）：`(查询 4CC, 等级)` → 作用范围
/// （**世界单位**，objdata aare→Area1..4 面）。返回 `None`/`<=0` =
/// 无范围数据或自身技 → 不画范围圈（只换准星光标，降级不阻断）。
/// 与 [`CastShapeProbe`] 同构第七探针（宿主快照注入，w3render 零目录依赖）
pub type CastRangeProbe = std::sync::Arc<dyn Fn(CastQuery, u8) -> Option<f32> + Send + Sync>;

/// 布防 → 范围查询对（S6-W3 纯函数）：技能直接 `(code, level)`；
/// 物品**槽位**要经运行时面板解析 4CC（物品在背包里换进换出，启动期
/// 探针闭包拿不到运行时数据——面板是唯一实时源），物品技能恒按
/// 等级 1 查（物品技能无逐级）
pub fn cast_range_query(
    arm: &CastArm,
    panel: Option<&w3proto::HeroPanel>,
) -> Option<(CastQuery, u8)> {
    match arm {
        CastArm::Ability { code, level, .. } => Some((CastQuery::Ability(*code), *level)),
        CastArm::Item { slot, .. } => {
            let (_, item, _) = panel?.items.iter().copied().find(|(s, _, _)| s == slot)?;
            Some((CastQuery::Item(item), 1))
        }
    }
}

/// HUD 热键位（真人操作链）：Q/W/E/R = 技能位 0..=3、1-6 = 物品槽
/// 0..=5。窗口层把 bevy `KeyCode` 映到这个枚举——位解析是纯逻辑，
/// 无窗口（默认特性）也能测
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudKey {
    Ability(u8),
    Item(u8),
}

/// HUD 热键位 → 布防。空技能位（未学/无技能）/空物品槽 = `None`
/// （如实无动作）；形态经探针（缺数据降级点目标）。面板入参是
/// `&HeroPanel`——观战位无面板的分支由调用方（窗口层）先行短路
pub fn arm_hud_key(
    panel: &w3proto::HeroPanel,
    probe: Option<&CastShapeProbe>,
    key: HudKey,
) -> Option<CastArm> {
    let shape =
        |q: CastQuery| -> CastShape { probe.and_then(|p| p(q)).unwrap_or(CastShape::Point) };
    match key {
        // 格序 = abilities 顺序（服务端技能册添加序）；等级取面板下发值
        HudKey::Ability(i) => {
            let (code, level) = panel.abilities.get(usize::from(i)).copied()?;
            if code == 0 {
                return None; // 空格（未学/无技能）
            }
            Some(CastArm::Ability {
                code,
                level,
                shape: shape(CastQuery::Ability(code)),
            })
        }
        // 面板 items 稀疏（非空槽 (槽位, 4CC, 充能)），按槽位取
        HudKey::Item(slot) => {
            let (_, item, _) = panel.items.iter().copied().find(|(s, _, _)| *s == slot)?;
            Some(CastArm::Item {
                slot,
                shape: shape(CastQuery::Item(item)),
            })
        }
    }
}

/// HUD 热键位 → 学技能命令（真人操作链第二刀）。与 [`arm_hud_key`] 的
/// 分工：布防是「要目标/落点」的姿态，学习**无目标**——不布防直接成令。
/// 面板侧两闸：技能位非空（code≠0）、学技余量 > 0；物品格没有「学」。
/// 语义闸（册内/上限/习得门槛/消点）在引擎侧——面板数据只做可用性
/// 提示级过滤，被引擎拒的令静默落空（与购买同纪律）
pub fn learn_hud_key(panel: &w3proto::HeroPanel, key: HudKey) -> Option<Order> {
    let HudKey::Ability(i) = key else {
        return None; // 物品格：无学习语义
    };
    let (code, _) = panel.abilities.get(usize::from(i)).copied()?;
    if code == 0 || panel.skill_points <= 0 {
        return None; // 空格（未学/无技能）/ 无学技余量
    }
    Some(Order::LearnSkill {
        unit: panel.hero,
        ability: code,
    })
}

/// 布防落令：布防后的左键 → 施法/用物品命令。
///
/// `Unit` 形点空地**不落令**（布防保持，玩家可重点——技能令给的是目标，
/// 不是 A 键那种姿态）；点中的是自己也照发（自施法合法，服务端语义闸裁决）
pub fn cast_command(
    scene: &Scene,
    screen: [f32; 2],
    hero: Option<EntityId>,
    arm: &CastArm,
) -> Option<Order> {
    let unit = hero?;
    match arm {
        CastArm::Ability { shape, .. } | CastArm::Item { shape, .. } => match shape {
            CastShape::Point => {
                let world = order_point(scene, screen)?;
                let (x, y) = (quant::encode_pos(world[0]), quant::encode_pos(world[1]));
                Some(order_of(arm, unit, 0, x, y))
            }
            CastShape::Unit => {
                let target = scene.pick(screen)?;
                Some(order_of(arm, unit, target, 0, 0))
            }
        },
    }
}

fn order_of(arm: &CastArm, unit: EntityId, target: EntityId, x: i16, y: i16) -> Order {
    match *arm {
        CastArm::Ability { code, level, .. } => Order::Cast {
            unit,
            ability: code,
            level,
            target,
            x,
            y,
        },
        CastArm::Item { slot, .. } => Order::UseItem {
            unit,
            slot,
            target,
            x,
            y,
        },
    }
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
        // 用物品（真人操作链）：与 Cast 同规——目标形式落在目标身上，
        // 点形式落在点击处
        Order::UseItem { target, .. } if target != 0 => scene.entity(target).map(|s| s.world),
        Order::UseItem { x, y, .. } => Some([quant::decode_pos(x), quant::decode_pos(y)]),
        // 学技能（真人操作链第二刀）：无落点——HUD 提示行即反馈
        Order::LearnSkill { .. } => None,
        // 聊天（真人聊天链）：无世界落点
        Order::Chat { .. } => None,
        // Shift 排队令（ADR-0017 分刀 1）：无落点——排队令不入执行拍，
        // 落点涟漪只给「已生效」的令；消费臂为穷举性保留（客户端 v1
        // 尚不上行排队令，W4 客户端刀接 shift 修饰键后走同路）
        Order::Queued { .. } => None,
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
}
