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
    // 右键点树/门/木桶 = 攻击它（G2 客户端点树腿；原版伐木同径）。
    // 只在**没有点中任何单位**时生效：点在友军身上仍按「走过去」，
    // 别让一棵背景树把友军点击改写成挥树
    if scene.pick(screen).is_none() {
        if let Some(d) = scene.destructible_at(screen) {
            return Some(Order::AttackTree {
                unit,
                destructible: d.id,
            });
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
    // 地面物品命中（G4 交互腿）：右键点物品 → 走过去拾——Move 到位 +
    // Queued(PickupItem)（到达拍弹栈转旁路，engine_pickup_item 射程闸
    // 在位即成——零新机制，走的是 Shift 队列既有路）。多选全员同往
    // 先到先得（原版同判；后到者引擎拒令如实失败，无副作用）。敌方
    // 单位优先于物品：踩在物品上的敌人是攻击目标，不是购物车
    if let Some(g) = scene.ground_item_at(screen) {
        let (x, y) = (quant::encode_pos(g.world[0]), quant::encode_pos(g.world[1]));
        let mut batch = Vec::with_capacity(units.len() * 2);
        for &u in units {
            batch.push(Order::Move { unit: u, x, y });
            if let Some(q) = Order::queued(Order::PickupItem {
                unit: u,
                item: g.id,
            }) {
                batch.push(q);
            }
        }
        return batch;
    }
    // 破坏物命中（G2 客户端点树腿）：右键点树 → 全体攻击那棵树。排在
    // 敌方单位与地面物品之后——树体积大（64 wu），抢在前面会把贴着树根
    // 的点击吞掉；且只在**没点中任何单位**时生效（点在友军身上是「走
    // 过去」，见 [`command`] 同款守卫）
    if scene.pick(screen).is_none() {
        if let Some(d) = scene.destructible_at(screen) {
            return units
                .iter()
                .map(|&u| Order::AttackTree {
                    unit: u,
                    destructible: d.id,
                })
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

/// M-点击对一组单位发移动（S6 热键收口：原版 M targeting——强制走位
/// 不攻击，点中敌单位也照走；attack_move_for 同构的布防落点臂）
pub fn move_for(scene: &Scene, screen: [f32; 2], units: &[EntityId]) -> Vec<Order> {
    let Some(world) = order_point(scene, screen) else {
        return Vec::new();
    };
    let (x, y) = (quant::encode_pos(world[0]), quant::encode_pos(world[1]));
    units
        .iter()
        .map(|&u| Order::Move { unit: u, x, y })
        .collect()
}

/// 停止对一组单位发令（S 点按的多选形态——A 双义先例：点按发令、
/// 按住仍下移平移）
pub fn stop_for(units: &[EntityId]) -> Vec<Order> {
    units.iter().map(|&u| Order::Stop { unit: u }).collect()
}

/// 保持姿态对一组单位发令（H 键的多选形态；SOLO 行 118）
pub fn hold_for(units: &[EntityId]) -> Vec<Order> {
    units.iter().map(|&u| Order::Hold { unit: u }).collect()
}

/// 巡逻对一组单位发令（P 键的多选形态；SOLO 行 118——落点=巡逻目标点，
/// 出发位由 sim 执行拍取各单位当前位置）
pub fn patrol_for(scene: &Scene, screen: [f32; 2], units: &[EntityId]) -> Vec<Order> {
    let Some(world) = order_point(scene, screen) else {
        return Vec::new();
    };
    let (x, y) = (quant::encode_pos(world[0]), quant::encode_pos(world[1]));
    units
        .iter()
        .map(|&u| Order::Patrol { unit: u, x, y })
        .collect()
}

// 施法瞄准族（S6-W3 体量拆分刀 299）：类型与落令迁 [`crate::cast`]——
// 本模块保位点/命令/标记语义。re-export 维持 `w3render::input::*`
// 既有路径稳定（w3cli/w3game 三引用点零改动）
pub use crate::cast::{
    arm_hud_key, cast_command, cast_range_query, item_drag_release, learn_hud_key, CastArm,
    CastQuery, CastRangeProbe, CastShape, CastShapeProbe, HudKey, ItemDrag, ReleaseHit,
};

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
    // 斜视档沿视线迭代贴地（W7）；flat 档内部退化为 screen_to_world
    let w = scene.ground_at_screen(screen);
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
        // 巡逻（P 键）：反馈标记落在巡逻目标点（与移动同规）
        Order::Patrol { x, y, .. } => Some([quant::decode_pos(x), quant::decode_pos(y)]),
        // 购物（3.4 购买链）：反馈标记落在商店身上
        Order::BuyItem { shop, .. } => scene.entity(shop).map(|s| s.world),
        // 用物品（真人操作链）：与 Cast 同规——目标形式落在目标身上，
        // 点形式落在点击处
        Order::UseItem { target, .. } if target != 0 => scene.entity(target).map(|s| s.world),
        Order::UseItem { x, y, .. } => Some([quant::decode_pos(x), quant::decode_pos(y)]),
        // 吃树令族（G3 交互腿穷举臂）：落点=树的世界坐标——scene 尚无
        // 破坏物渲染（渲染腿窗在途），v1 无落点（HUD 提示行即反馈，
        // LearnSkill 同规）
        Order::UseItemOnDestructable { .. } => None,
        // 攻击破坏物（G2 客户端点树腿）：落点=树的世界坐标（场景破坏物
        // 标记层随本刀入 Scene；树上行前那一拍树已倒则退化为无落点——
        // 命令会换来一条拒令，不该再画涟漪）
        Order::AttackTree { destructible, .. } => scene
            .destructibles
            .iter()
            .find(|d| d.id == destructible)
            .map(|d| d.world),
        // 拾取令族（G4 地面物品穷举臂）：落点=物品世界坐标——客户端
        // 地面层渲染归交互腿，v1 无落点（LearnSkill 同规）
        Order::PickupItem { .. } => None,
        // 槽位交换/丢弃（S6 物品拖拽穷举臂）：无世界落点——背包内/脚下
        // 操作，HUD 格面变化即反馈（LearnSkill 同规）；客户端拖拽交互
        // 归 app 面空闲刀
        Order::SwapItemSlots { .. } | Order::DropItem { .. } => None,
        // 保持姿态（H 键穷举臂）：无落点——原地保持，HUD 提示行即反馈
        Order::Hold { .. } => None,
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

/// 命令的可读描述（HUD 一行）
pub fn describe(o: &Order) -> String {
    match *o {
        Order::Move { x, y, .. } => format!("move ({x},{y})"),
        Order::Attack { target, .. } => format!("attack #{target}"),
        Order::Stop { .. } => "stop".to_string(),
        Order::AttackMove { x, y, .. } => format!("attack-move ({x},{y})"),
        Order::Patrol { x, y, .. } => format!("patrol ({x},{y})"),
        // 购买令（153 刀全链）：客户端尚无商店 UI 入口——describe 是所有
        // 命令的必经描点，先给可读形态（录像回放/调试 HUD 会看到）
        Order::BuyItem { item, shop, .. } => format!("buy {:08x} @ #{shop}", item as u32),
        Order::Cast {
            ability, target, ..
        } => {
            if target != 0 {
                format!("cast {:08x} -> #{target}", ability as u32)
            } else {
                format!("cast {:08x}", ability as u32)
            }
        }
        // 排队令（ADR-0017 分刀 1 补臂——2dc947c 板行第④件只落了
        // marker_point，describe 臂经零日刀收口）：内令已线编码，
        // v1 不解码只标形态（HUD 一行可读性 vs 解码复杂度——内令的
        // 完整可读描述归队列消费半边刀）
        Order::Queued { .. } => "queue".to_string(),
        // 用物品（真人操作链）：槽位是玩家视角的主键（物品解析在服务器）
        Order::UseItem { slot, target, .. } => {
            if target != 0 {
                format!("use slot {slot} -> #{target}")
            } else {
                format!("use slot {slot}")
            }
        }
        // 吃树令族（G3 交互腿穷举臂）：目标位是破坏物世界 id（下行静态
        // 册同一 id 空间）——客户端点击选树腿归渲染腿窗，先给可读形态
        Order::UseItemOnDestructable {
            slot, destructible, ..
        } => {
            format!("use slot {slot} -> tree#{destructible}")
        }
        // 拾取令族（G4 地面物品穷举臂）：目标位是 VM 句柄号（下行
        // GroundItems 同一 id 空间）
        Order::PickupItem { item, .. } => format!("pick up #{item}"),
        // 保持姿态（H 键穷举臂）
        Order::Hold { .. } => "hold".to_string(),
        // 学技能（真人操作链第二刀）：目标位是技能 4CC
        Order::LearnSkill { ability, .. } => format!("learn {:08x}", ability as u32),
        // 聊天（真人聊天链）：无目标反馈——经服务器台账与脚本世界消化
        Order::Chat { .. } => "chat".to_string(),
        // 槽位交换/丢弃（S6 物品拖拽穷举臂）：HUD 一行可读形态
        Order::SwapItemSlots { a, b, .. } => format!("swap slots {a}<->{b}"),
        Order::DropItem { slot, .. } => format!("drop slot {slot}"),
        Order::AttackTree { destructible, .. } => format!("attack tree#{destructible}"),
    }
}

#[cfg(test)]
mod tests;
