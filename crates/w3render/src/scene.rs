//! 场景推导：`ClientView` + 地形 → 一帧可画的东西。
//!
//! # 这一层为什么存在
//!
//! 它**不依赖 bevy、不依赖 GPU、不依赖窗口**，所以能在 CI 里跑：
//! 喂一局真实命令流进去，断言"英雄在视野内、血条比例对、阵亡后不再出现"。
//! 如果把这些判断写进 bevy 系统里，测试就得起窗口，大多数 CI 没有显示器。
//!
//! # 反开图约束
//!
//! 输入只有 `ClientView`——服务器按可见性过滤后的结果。渲染层**没有别的数据源**：
//! 它连 `w3sim` 都不在依赖图里（见 Cargo.toml 的说明），
//! 想画一个自己看不见的单位，连查表的地方都没有。
//!
//! 本文件只装**数据模型**（一帧可画的东西长什么样）；跨帧状态机
//! （相机/飘字/闪烁/美术表）在 [`renderer`]，测试随模块（`scene/tests.rs`）。

use w3proto::{EntityId, EntityKind, PlayerId, Tick};

use crate::camera::Camera;
use crate::color::Rgba;
use crate::terrain::TerrainImage;
use std::sync::Arc;
use w3formats::blp::Texture;

pub mod heights;
pub mod model;
mod renderer;
#[cfg(test)]
mod tests;

pub use heights::HeightField;
pub use model::{Act, Animator, Bank, SeqPick, UnitDraw, UnitModel};
pub use renderer::Renderer;

/// 实体在世界里的直径（世界单位）。数值按原版观感估：
/// 基地比英雄大一圈，小兵更小——**尺寸即信息**，不用额外画图标。
fn world_size(kind: EntityKind) -> f32 {
    match kind {
        EntityKind::Ancient => 150.0,
        EntityKind::Hero => 96.0,
        EntityKind::Melee => 64.0,
        // 桥接摆件：中立杂兵/建筑观感，最小圈
        EntityKind::Script => 48.0,
    }
}

/// 实体外形。**形状即身份**：一眼分出英雄、建筑、小兵，
/// 不用靠颜色（颜色已经被阵营占满了）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// 方形：建筑与小兵
    Square,
    /// 圆形：英雄（战场上只有 6 个，圆形在密集兵线里最好认）
    Circle,
}

/// 一个地面物品标记（G4 交互腿）：视野内地面物品的绘制/命中投影——
/// [`crate::scene::Scene::ground_items`] 的条目。v1 金色小方块图标
/// （物品 4CC → 真图标 BLP 归美术链余量）；`id` = VM 句柄号（拾取令
/// [`w3proto::Order::PickupItem`] 的 item 主键——下行 GroundItems 同
/// id 空间）
#[derive(Debug, Clone, PartialEq)]
pub struct GroundItem {
    pub id: u32,
    pub code: i32,
    /// 世界坐标
    pub world: [f32; 2],
    /// 屏幕像素中心（点选判定用）
    pub screen: [f32; 2],
}

/// 破坏物点选直径（世界单位）。假设档：与 `Melee` 同级 64——树/门/木桶
/// 的 `selcircsize` 列尚未随下行带出（G3 下行面只带 id/4CC/位置/血量），
/// 先按兵级体积取，密集林道下不会互相吞点
pub const DESTRUCT_PICK_SIZE: f32 = 64.0;

/// 一个可点选的破坏物标记（G2 客户端点树腿）：[`Scene::destructibles`]
/// 的条目——**只为命中与落点服务，不参与光栅化**（3D 地形面由
/// `app/terrain3d` 画树，2D 出图仍不画树，故加此层不改变任何像素基线）。
/// `id` = 下行静态册同一 id 空间 = [`w3proto::Order::AttackTree`] 的
/// destructible 主键
#[derive(Debug, Clone, PartialEq)]
pub struct DestructibleMark {
    pub id: u32,
    /// 类型 4CC（DestructableData 行键，如 ATtr/NTtw）
    pub kind: i32,
    /// 世界坐标
    pub world: [f32; 2],
    /// 屏幕像素中心（点选判定用）
    pub screen: [f32; 2],
    /// 屏幕像素直径（[`DESTRUCT_PICK_SIZE`] × 相机缩放）
    pub size_px: f32,
}

/// 一个待绘制的实体
#[derive(Debug, Clone, PartialEq)]
pub struct Sprite {
    pub id: EntityId,
    pub kind: EntityKind,
    pub team: u8,
    /// 世界坐标
    pub world: [f32; 2],
    /// 屏幕像素中心（headless 出图与点选判定用；Bevy 侧直接用 world）
    pub screen: [f32; 2],
    /// 屏幕像素直径
    pub size_px: f32,
    pub fill: Rgba,
    pub shape: Shape,
    /// 描边：自己操控的单位给金色，其余为 None
    pub outline: Option<Rgba>,
    /// 血量比例 0..=1
    pub hp_frac: f32,
    /// 是否画血条。小兵不画：兵线上二十来个小兵各顶一条血条，
    /// 画面会变成一堆绿条，反而看不见英雄在哪
    pub show_hp_bar: bool,
    /// 受击闪烁强度 0..=1（绘制时向白色插值）
    pub flash: f32,
    /// 是否是自己操控的英雄
    pub is_self: bool,
    /// 迷雾残影：走出视野的建筑以"最后所见"冻结显示（压向石灰色、不闪烁）。
    /// 不可点选——它不在战场上了，只在玩家的记忆里
    pub ghost: bool,
    /// 幻象（切片④，勘察 5e6e74d）：复制核造出的镜像——半透明渲染
    /// （DotA 观感，贴图 alpha 0.60）。**与 ghost 正交且 ghost 优先**
    /// （冻结残影保持冻结观感）；可点可选可打（它是真单位，不是记忆）
    pub illusion: bool,
    /// 单位贴图在 [`Scene::arts`] 里的下标；`None` = 没有美术，画色块
    pub art: Option<u16>,
}

/// 飘字（伤害/阵亡）。生命周期由 [`Renderer`] 管理。
#[derive(Debug, Clone, PartialEq)]
pub struct FloatText {
    pub screen: [f32; 2],
    pub text: String,
    pub color: Rgba,
    /// 0..=1，越大越接近消失
    pub progress: f32,
}

/// 命令落点标记的种类。颜色不同，一眼区分"走过去"和"打它"
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerKind {
    Move,
    Attack,
}

/// 一次命令的落点反馈（地面上的一圈涟漪）
///
/// 存在的理由：命令要到下一个 tick 才生效，服务器 20Hz、渲染 60fps，
/// 中间这段空窗如果不给任何反馈，玩家会以为点错/没点上，然后反复点。
#[derive(Debug, Clone, PartialEq)]
pub struct Marker {
    pub world: [f32; 2],
    pub screen: [f32; 2],
    pub kind: MarkerKind,
    /// 0..=1，越大越接近消失
    pub progress: f32,
}

/// 一帧的完整绘制清单
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub tick: Tick,
    pub camera: Camera,
    pub viewport: [f32; 2],
    /// 底图：贴图本体 + 它覆盖的世界矩形（Bevy 按此摆 sprite）
    pub terrain: TerrainImage,
    /// 高度场快照（W7 斜视档）：`Some` 时 [`Self::ground_at_screen`] 走
    /// 迭代贴地反投影、`Sprite::screen` 含高度位移；`None`（默认）＝
    /// 一切行为与本刀之前逐字节相同
    pub heights: Option<Arc<HeightField>>,
    /// 只含视野内的实体，按 id 升序（顺序稳定，出图可做逐像素回归）
    pub entities: Vec<Sprite>,
    /// 单位贴图表（`Sprite::art` 的下标指向这里）。空 = 全色块
    pub arts: Vec<Arc<Texture>>,
    pub floats: Vec<FloatText>,
    /// 命令落点标记（最多几条，按产生顺序）
    pub markers: Vec<Marker>,
    /// 当前选中的实体集合（S6-W1 多选；空 = 无选，**首个是领队**——HUD
    /// 详情/施法代表）。成员可以是视野外的：选中一个走出视野的单位
    /// 不该丢选中。id 升序（框选天然序）+ 加选追加尾
    pub selection: Vec<EntityId>,
    /// 地面物品标记（G4 交互腿）：id 序（ClientView.ground_items 的
    /// BTreeMap 序——确定性纪律）。压单位层之下绘制
    pub ground_items: Vec<GroundItem>,
    /// 可点选破坏物（G2 客户端点树腿）：id 序（ClientView.destructibles
    /// 的 BTreeMap 序——确定性纪律），**只含存活位**（死树不可点：点上去
    /// 按空地处理，走过去看看）。不参与光栅化（见 [`DestructibleMark`]）
    pub destructibles: Vec<DestructibleMark>,
    /// 视野外被剔除的数量（诊断用：它应该随相机移动而变化）
    pub culled: usize,
    /// 对局结束提示（winner = 队伍号）
    pub game_over: Option<u8>,
    /// 自己操控的英雄 id
    pub hero: Option<EntityId>,
    pub me: Option<PlayerId>,
}

impl Scene {
    pub fn entity(&self, id: EntityId) -> Option<&Sprite> {
        self.entities.iter().find(|s| s.id == id)
    }

    /// 地面物品点选（G4 交互腿）：屏幕点命中的物品（最近者）。命中半径
    /// = 图标 8px + [`crate::input::PICK_SLOP`]——比单位小（物品是小件，
    /// 误点面控制住；引擎侧另有 100 世界单位射程闸兜底）
    pub fn ground_item_at(&self, screen: [f32; 2]) -> Option<&GroundItem> {
        self.ground_items
            .iter()
            .filter(|g| {
                let dx = screen[0] - g.screen[0];
                let dy = screen[1] - g.screen[1];
                let r = 8.0 + crate::input::PICK_SLOP;
                dx * dx + dy * dy <= r * r
            })
            .min_by(|a, b| {
                // 同点多物：屏幕 y 大者（更南=更近）优先，同 y 取 id 大
                b.screen[1].total_cmp(&a.screen[1]).then(b.id.cmp(&a.id))
            })
    }

    /// 破坏物点选（G2 客户端点树腿）：屏幕点命中的破坏物（最上层者）。
    /// 命中半径 = 半个体积 + [`crate::input::PICK_SLOP`]；同点多树取「最
    /// 上层」——与 [`Self::pick`] 同一遮挡顺序（世界 y 大者更南=后画），
    /// 同 y 取 id 大者，保证「看见哪棵树压在上面」与「点到哪棵树」一致
    pub fn destructible_at(&self, screen: [f32; 2]) -> Option<&DestructibleMark> {
        self.destructibles
            .iter()
            .filter(|d| {
                let dx = screen[0] - d.screen[0];
                let dy = screen[1] - d.screen[1];
                let r = d.size_px * 0.5 + crate::input::PICK_SLOP;
                dx * dx + dy * dy <= r * r
            })
            .max_by(|a, b| {
                b.world[1]
                    .total_cmp(&a.world[1])
                    .then(b.world[0].total_cmp(&a.world[0]))
                    .then(a.id.cmp(&b.id))
            })
    }

    /// 本地视点的队伍号（S6-W1）：`me/3` 与 [`Self::is_enemy_of_me`]
    /// 同源约定；me 未知（观战/未收到 Welcome）→ `None`（框选/同类选
    /// 以此判定「无指挥权，不选」）
    pub fn my_team(&self) -> Option<u8> {
        self.me.map(|p| p / 3)
    }

    /// 屏幕点 → 落点地面世界坐标（W7 斜视档入口）。
    ///
    /// flat 档＝`camera.screen_to_world`（高度场不参与）。斜视档沿视线
    /// 迭代贴地——**输入层（点选/框选/下命令/施法瞄准）一律走这里**，
    /// 不许直连 `screen_to_world`：斜视下那条 2D 反投影落到的是「视平面
    /// 上的地」，不是玩家看到的地面，点哪儿都偏北
    pub fn ground_at_screen(&self, screen: [f32; 2]) -> [f32; 2] {
        match &self.heights {
            None => self.camera.screen_to_world(screen, self.viewport),
            Some(h) => self
                .camera
                .ground_unproject(screen, self.viewport, |p| h.at(p[0], p[1])),
        }
    }

    /// 点选：返回屏幕点命中的实体。
    ///
    /// 命中规则与光栅化**同一套遮挡顺序**（南边压北边，同 y 时 id 大的后画），
    /// 所以"看见谁在上面"和"点到谁"永远一致——两边各写一份必然错位。
    pub fn pick(&self, screen: [f32; 2]) -> Option<EntityId> {
        self.entities
            .iter()
            // 残影不可点：点上去按空地处理（走过去看看），
            // 而不是对着一段记忆发起攻击
            .filter(|s| !s.ghost)
            .filter(|s| {
                let dx = screen[0] - s.screen[0];
                let dy = screen[1] - s.screen[1];
                let r = s.size_px * 0.5 + crate::input::PICK_SLOP;
                dx * dx + dy * dy <= r * r
            })
            .max_by(|a, b| {
                // "最上层"= y 最小（最南，后画），同 y 时 id 大的后画
                b.world[1].total_cmp(&a.world[1]).then(a.id.cmp(&b.id))
            })
            .map(|s| s.id)
    }

    /// 该实体对我而言是否敌对。自己是谁未知时一律当作"不是敌人"：
    /// 宁可漏一次攻击（右键会退化成移动），也不要对友军发出攻击命令。
    pub fn is_enemy_of_me(&self, id: EntityId) -> bool {
        let (Some(me), Some(e)) = (self.me, self.entity(id)) else {
            return false;
        };
        // 队伍约定：0..2 西、3..5 东（与 w3server 的 slot 分配一致）
        e.team != me / 3
    }
}
