//! 施法瞄准族（299 体量拆分刀，纯搬家零语义）：布防数据模型 + HUD
//! 热键解析 + 布防落令。位点是纯逻辑（无窗口、默认特性可测——测试在
//! [`crate::input`] 侧共用其夹具，经本模块 re-export 引用）。
//!
//! 路径稳定：[`crate::input`] 对本模块全部公开项 re-export——
//! `w3render::input::CastShapeProbe` 等既有路径不变。

use w3proto::{quant, EntityId, Order};

use crate::scene::Scene;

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

/// 物品拖拽态（S6-W3 客户端半边）：按下物品格时记录（槽位 + 按下
/// 屏幕位）。位移超窗层的拖拽阈值（marquee 同款 6px——判定在窗口层，
/// 位点是纯逻辑无窗口依赖）= 拖拽成立，同时撤下按下拍的布防——
/// 点击=布防的手感不变（未拖松手即原路径）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemDrag {
    pub slot: u8,
    pub from: [f32; 2],
}

/// 拖拽松手点的命中面（裁决入参——窗口层把松手点的 UI 命中归并三态）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseHit {
    /// 世界区（非任何面板命中）——丢弃落地（坐标=单位位，引擎记账）
    World,
    /// 另一物品格——换位/移动
    ItemSlot(u8),
    /// 非物品的面板区（技能格/小地图/商店）——取消：手滑保护，
    /// 技能格上的松手绝不丢装
    OtherPanel,
}

/// 物品拖拽松手裁决（S6-W3 客户端半边）：拖拽已成立（位移超阈值由
/// 调用方判定）时的三态——另一物品格 → [`Order::SwapItemSlots`]
/// （同格 = 拖回原位，取消）；世界区 → [`Order::DropItem`]；非物品
/// 面板区 → 取消。单位源 = 面板 `hero`（背包权威的下行投影——与
/// arm/learn 同源，观战位无面板不进拖拽态）
pub fn item_drag_release(
    panel: &w3proto::HeroPanel,
    drag: ItemDrag,
    hit: ReleaseHit,
) -> Option<Order> {
    match hit {
        ReleaseHit::ItemSlot(b) if b != drag.slot => Some(Order::SwapItemSlots {
            unit: panel.hero,
            a: drag.slot,
            b,
        }),
        ReleaseHit::World => Some(Order::DropItem {
            unit: panel.hero,
            slot: drag.slot,
        }),
        // 同格拖回 / 非物品面板区：取消
        _ => None,
    }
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
                let world = crate::input::order_point(scene, screen)?;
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
