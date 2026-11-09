//! 跨帧渲染状态机：相机、飘字、受击闪烁、上一帧血量、单位美术表。
//!
//! 设计成"持有状态 + 纯函数式 `update`"，而不是一堆 bevy Resource：
//! 这样同一条路径既喂给窗口也喂给 headless 出图，两边不会各写一份逻辑。
//! 数据模型（Scene/Sprite/…）在 [`super`]，本模块只管怎么把它推出来。

use std::collections::BTreeMap;
use std::sync::Arc;

use w3formats::blp::Texture;
use w3proto::{ClientView, EntityId, EntityKind, GameEvent, PlayerId, Tick};

use crate::camera::{Bounds, Camera};
use crate::color::{
    self, Rgba, FLASH, GHOST, HP_BACK, HP_FILL, SELF_OUTLINE, SHOP_FILL, SHOP_OUTLINE, TEAM_COLORS,
};
use crate::terrain::{bake, BakeOptions, TerrainImage};
use w3formats::w3e::Terrain;

use super::heights;
use super::{world_size, FloatText, HeightField, Marker, MarkerKind, Scene, Shape, Sprite};

/// 飘字存活时间（秒）。`pub(super)`：scene/tests.rs 的生命周期断言引用
pub(super) const FLOAT_LIFE: f32 = 0.9;
/// 命令落点标记存活时间（秒）。比飘字短：它只用来"确认点到了"，
/// 停留太久会被误读成"单位还没走到"
const MARKER_LIFE: f32 = 0.55;
/// 商店/酒馆的 building 档体积倍率（223 余量①）：店是可点建筑不是
/// 小兵——大于单位一个量级才能在色块海里被认出来（×1.8 = Ancient
/// 与 Melee 之间的档位感）
const SHOP_SIZE_BOOST: f32 = 1.8;
/// 飘字每帧上浮像素
const FLOAT_RISE: f32 = 56.0;
/// 受击闪烁衰减（每秒衰减量）
const FLASH_DECAY: f32 = 3.2;
/// 相机跟随系数（每秒）——不是硬跟随，硬跟随会让镜头抖得像摄像机坏了
const FOLLOW_RATE: f32 = 7.0;

struct ActiveFloat {
    world: [f32; 2],
    text: String,
    color: Rgba,
    age: f32,
}

struct ActiveMark {
    world: [f32; 2],
    kind: MarkerKind,
    age: f32,
}

/// 跨帧状态的持有者：相机、飘字、受击闪烁、上一帧血量。
///
/// 设计成"持有状态 + 纯函数式 `update`"，而不是一堆 bevy Resource：
/// 这样同一条路径既喂给窗口也喂给 headless 出图，两边不会各写一份逻辑。
pub struct Renderer {
    pub camera: Camera,
    pub bounds: Bounds,
    pub viewport: [f32; 2],
    pub terrain: TerrainImage,
    /// 自己操控的英雄
    pub hero: Option<EntityId>,
    /// 自己是谁（用于区分友方颜色）
    pub me: Option<PlayerId>,
    /// 是否让相机跟随英雄
    pub follow_hero: bool,
    /// 当前选中的实体集合（S6-W1 多选；空 = 无选，首个是领队）。
    /// 输入层写入，绘制层只读
    pub selection: Vec<EntityId>,
    floats: Vec<ActiveFloat>,
    marks: Vec<ActiveMark>,
    /// `pub(super)`：scene/tests.rs 的残影断言直捅闪烁表（"故意篡改状态"类
    /// 测试——§4.1 的可见性档位，仍不越出 scene 子树）
    pub(super) flash: BTreeMap<EntityId, f32>,
    last_hp: BTreeMap<EntityId, u32>,
    last_tick: Option<Tick>,
    /// 单位美术：按 (kind, team) 挂贴图（两阵营同图就各挂一份）
    art: BTreeMap<(EntityKind, u8), Arc<Texture>>,
    /// 高度场快照（W7）：`Some` ＝ 斜视档——`Sprite::screen` 抬高度、
    /// 输入落点走迭代贴地。`None`（默认）＝ flat 档，一切与本刀之前
    /// 逐字节相同
    heights: Option<Arc<HeightField>>,
}

impl Renderer {
    /// 按地图烘焙底图并建立默认相机（**游戏视角**，不是整图缩略）
    pub fn new(terrain: &Terrain, viewport: [f32; 2], opts: BakeOptions) -> Self {
        Self::from_image(bake(terrain, opts), viewport)
    }

    /// 复用已烘焙的底图（重连/重开一局时不必重算几 MiB）
    ///
    /// 初始缩放取"游戏视角"与"整图入画"的较大者：
    /// - 大图（DotA 16384）：`DEFAULT_SCALE` 更大，看到的是局部战场，正确；
    /// - 小图（自制 2048 竞技场）：fit 更大，否则视野比地图还宽，
    ///   镜头又会被夹在边界上，两侧留出两条黑边，看着像地图没加载完。
    pub fn from_image(terrain: TerrainImage, viewport: [f32; 2]) -> Self {
        let bounds = terrain.bounds;
        let fit =
            (viewport[0] / bounds.width().max(1.0)).max(viewport[1] / bounds.height().max(1.0));
        Self {
            camera: Camera::new(
                bounds.center(),
                Camera::DEFAULT_SCALE.max(fit).min(Camera::MAX_SCALE),
            ),
            bounds,
            viewport,
            terrain,
            hero: None,
            me: None,
            follow_hero: true,
            selection: Vec::new(),
            floats: Vec::new(),
            marks: Vec::new(),
            flash: BTreeMap::new(),
            last_hp: BTreeMap::new(),
            last_tick: None,
            art: BTreeMap::new(),
            heights: None,
        }
    }

    /// 开斜视档（W7 GPU 地形）：挂高度场 + 相机换 90°/52° 斜俯视基。
    ///
    /// 只由窗口端在拿到 3D 供给（w3e 已解析、美术已装）时调用；headless
    /// 出图/回放/CI 一律不调——flat 档的逐像素回归基线因此一字不动
    pub fn enable_oblique(&mut self, heights: Arc<HeightField>) {
        self.camera.oblique = Some(crate::camera::Oblique::default_basis());
        self.heights = Some(heights);
    }

    /// 当前是否斜视档（窗口端用来分流 billboard/色块绘制路径）
    pub fn oblique(&self) -> bool {
        self.heights.is_some()
    }

    /// 挂一张单位贴图（解码自 BLP，见 `w3formats::blp`）。
    /// 挂图后该类实体以贴图绘制，原色块退为阵营底衬；
    /// 不挂任何贴图时行为与之前完全一致（色块）
    pub fn set_art(&mut self, kind: EntityKind, team: u8, tex: Texture) {
        self.art.insert((kind, team), Arc::new(tex));
    }

    /// 美术表（窗口端把它一次性转成 GPU 句柄；迭代顺序 = [`Scene::arts`] 的下标序）
    pub fn arts(&self) -> &BTreeMap<(EntityKind, u8), Arc<Texture>> {
        &self.art
    }

    /// 窗口尺寸变化
    pub fn resize(&mut self, viewport: [f32; 2]) {
        self.viewport = viewport;
        self.camera.clamp_to(viewport, &self.bounds);
    }

    /// 选中一组（空 = 取消选择；**首个是领队**——HUD 详情/施法代表）。
    /// 选中视野外的单位也允许：命令下达后单位走出视野，选择不该被
    /// "看不见"这件事抹掉
    pub fn select(&mut self, ids: Vec<EntityId>) {
        self.selection = ids;
    }

    /// 单选便捷形态（S6-W1 之前的调用面语义不变：`None` = 清空）
    pub fn select_one(&mut self, id: Option<EntityId>) {
        self.selection = id.into_iter().collect();
    }

    /// 画一次命令落点。只是表现层反馈，不改任何模拟状态。
    pub fn mark(&mut self, world: [f32; 2], kind: MarkerKind) {
        // 只留最近几条：连点十次不该堆成一片
        const MAX_MARKS: usize = 6;
        if self.marks.len() >= MAX_MARKS {
            self.marks.remove(0);
        }
        self.marks.push(ActiveMark {
            world,
            kind,
            age: 0.0,
        });
    }

    /// 相机立刻对准某点（开局不用从地图中心飞过去）
    pub fn snap_to(&mut self, world: [f32; 2]) {
        self.camera.center = world;
        self.camera.clamp_to(self.viewport, &self.bounds);
    }

    /// 推进一帧：更新相机、飘字、闪烁，产出绘制清单。
    ///
    /// `dt` 是秒。用传入值而非内部计时，是为了 headless 出图能用固定步长，
    /// 让同一份录像每次渲染出完全相同的帧。
    pub fn update(&mut self, view: &ClientView, dt: f32) -> Scene {
        // 购后英雄自推（S2 酒馆选人链）：脚本局握手 hero=None（英雄要等
        // 选人成交后才由脚本创建），HeroPanel 按玩家定向下发、面板主 id
        // 即买成的英雄——hero 未知期以面板自认领，镜头跟随/右键/施法自此
        // 解锁。观察位无面板（不定向下发）→ 永不认领，语义保持
        if self.hero.is_none() {
            if let Some(hero) = view.panel.as_ref().map(|p| p.hero).filter(|&h| h != 0) {
                self.hero = Some(hero);
                // 开局选中自己的英雄（与握手英雄路径同款开局体验）
                if self.selection.is_empty() {
                    self.selection = vec![hero];
                }
            }
        }
        self.handle_events(view);
        self.follow_camera(view, dt);
        self.age_effects(dt);
        self.build(view)
    }

    /// 不发新帧时也要推进（窗口空转时让飘字自然消散）
    pub fn tick_effects(&mut self, view: &ClientView, dt: f32) -> Scene {
        self.age_effects(dt);
        self.build(view)
    }

    fn handle_events(&mut self, view: &ClientView) {
        if self.last_tick == Some(view.tick) {
            return; // 同一 tick 重复到达（关键帧重发），别把飘字叠两遍
        }
        self.last_tick = Some(view.tick);

        let pos_of = |id: EntityId| view.entities.get(&id).map(|e| [e.x as f32, e.y as f32]);

        for ev in &view.events {
            match *ev {
                GameEvent::Damage {
                    source: _,
                    target,
                    amount,
                } => {
                    if let Some(p) = pos_of(target) {
                        self.floats.push(ActiveFloat {
                            world: p,
                            text: format!("-{amount}"),
                            color: color::DAMAGE_TEXT,
                            age: 0.0,
                        });
                        self.flash.insert(target, 1.0);
                    }
                    // 掉血也会走下面 last_hp 差分（多重来源），这里只负责飘字
                }
                GameEvent::Died { unit, killer } => {
                    if let Some(p) = pos_of(unit) {
                        self.floats.push(ActiveFloat {
                            world: p,
                            text: "✝".to_string(),
                            color: color::DEATH_TEXT,
                            age: 0.0,
                        });
                    }
                    let _ = killer;
                }
            }
        }
    }

    fn follow_camera(&mut self, view: &ClientView, dt: f32) {
        if !self.follow_hero {
            self.camera.clamp_to(self.viewport, &self.bounds);
            return;
        }
        // 跟随目标：有英雄跟英雄；选人期（hero=None——脚本局英雄选人
        // 成交后才生）锚在「距卖英雄的店最近的己方单位」——酒馆交互
        // 代理所在即真人开窗该去的地方（可见酒馆、点击选人可达）。
        // 不用单位群质心：DotA 每玩家的代理+信使横跨全图两簇（220 冒烟
        // 实证座位 9 = 西北 2 代理 + 东侧信使），质心落两簇中点的无人区。
        // 英雄离场（迷雾/阵亡）不切锚、无英雄店/units 空（PlayerUnits
        // 未到/观察位）无锚——都不给目标，镜头留在原地
        let target = match self.hero {
            Some(hero) => view.entities.get(&hero).map(|e| [e.x as f32, e.y as f32]),
            None => pick_anchor(view),
        };
        let Some(target) = target else {
            return; // 英雄不在视野/已阵亡：镜头留在原地，别乱飞到地图中心
        };
        // 指数收敛用 1-(1-k)^dt 的整数幂近似：dt≈1/60 时与 1-exp(-k·dt) 差异 <1%
        let t = 1.0 - (1.0 - (FOLLOW_RATE * dt).min(0.99)).max(0.0);
        self.camera.follow(target, t, self.viewport, &self.bounds);
    }

    fn age_effects(&mut self, dt: f32) {
        self.floats.retain_mut(|f| {
            f.age += dt;
            f.age < FLOAT_LIFE
        });
        self.marks.retain_mut(|m| {
            m.age += dt;
            m.age < MARKER_LIFE
        });
        self.flash.retain(|_, v| {
            *v = (*v - FLASH_DECAY * dt).max(0.0);
            *v > 0.0
        });
    }

    fn build(&mut self, view: &ClientView) -> Scene {
        // 斜视档：投影中心钉在注视地面上（镜头平移时画面不整体上下漂），
        // 剔除外扩带高度极差。flat 档两步都是空操作
        let z_span = self.heights.as_ref().map_or(0.0, |h| h.span());
        if let Some(h) = &self.heights {
            let c = self.camera.center;
            self.camera.z_ref = h.at(c[0], c[1]);
        }
        let view_bounds = self.camera.visible_span(self.viewport, z_span);
        // 剔除时外扩半个最大实体，避免边缘单位的描边被切掉一半
        let cull_bounds = view_bounds.inflate(world_size(EntityKind::Ancient) * 0.5);

        // 美术表：BTreeMap 按 (kind, team) 有序 → 下标帧间稳定，
        // 渲染端拿 Sprite::art 对 Scene::arts 取图即可
        let arts: Vec<Arc<Texture>> = self.art.values().cloned().collect();
        let art_ix: BTreeMap<(EntityKind, u8), u16> = self
            .art
            .keys()
            .enumerate()
            .map(|(i, k)| (*k, i as u16))
            .collect();

        let mut entities = Vec::with_capacity(view.entities.len());
        // 地面物品标记（G4 交互腿）：id 序（BTreeMap 序）；同 cull 口径，
        // 屏幕投影与实体同式（斜视档带高度——物品也贴地）
        let ground_items: Vec<crate::scene::GroundItem> = view
            .ground_items
            .values()
            .map(|e| {
                let world = [f32::from(e.x), f32::from(e.y)];
                crate::scene::GroundItem {
                    id: e.id,
                    code: e.code,
                    world,
                    screen: self.camera.project3(
                        [
                            world[0],
                            world[1],
                            heights::at(&self.heights, world[0], world[1]),
                        ],
                        self.viewport,
                    ),
                }
            })
            .collect();
        // 可点选破坏物（G2 客户端点树腿）：只留存活位（死树按空地处理，
        // 不参与命中）；同 cull 口径（视野外不投、省掉 DotA 3.6k 棵树的
        // 逐帧投影），屏幕投影与实体同式（斜视档贴地高度——树也贴地）
        let destructibles: Vec<crate::scene::DestructibleMark> = view
            .destructibles
            .values()
            .filter(|d| d.alive)
            .filter_map(|d| {
                let world = [f32::from(d.x), f32::from(d.y)];
                if !cull_bounds.contains(world) {
                    return None;
                }
                Some(crate::scene::DestructibleMark {
                    id: d.id,
                    kind: d.kind,
                    world,
                    screen: self.camera.project3(
                        [
                            world[0],
                            world[1],
                            heights::at(&self.heights, world[0], world[1]),
                        ],
                        self.viewport,
                    ),
                    size_px: crate::scene::DESTRUCT_PICK_SIZE * self.camera.scale,
                })
            })
            .collect();
        let mut culled = 0usize;
        let mut hp_now = BTreeMap::new();

        for (id, e) in &view.entities {
            let world = [e.x as f32, e.y as f32];
            hp_now.insert(*id, e.hp);
            // 掉血触发闪烁（有些伤害不走 Damage 事件，比如环境/脚本）
            if let Some(prev) = self.last_hp.get(id) {
                if e.hp < *prev {
                    self.flash.entry(*id).or_insert(0.6);
                }
            }
            if !cull_bounds.contains(world) {
                culled += 1;
                continue;
            }
            let size_px = world_size(e.kind) * self.camera.scale;
            // 商店/酒馆 building 档（223 余量①）：店与单位同为 Script
            // 色块——体积 ×1.8 + 石青铜填充 + 青铜描边让「哪栋可点」
            // 一眼可辨（队伍色回答「谁的兵」，建筑画结构色不画兵种
            // 色）；体积直接进 pick 半径，点击可达性同涨
            let is_shop = view.shops.contains_key(id);
            let (size_px, shop_outline) = if is_shop {
                (size_px * SHOP_SIZE_BOOST, Some(SHOP_OUTLINE))
            } else {
                (size_px, None)
            };
            let team = TEAM_COLORS[(e.team as usize).min(TEAM_COLORS.len() - 1)];
            let is_self = Some(*id) == self.hero;
            // 残影压向石灰色、不闪烁：它只是记忆，不在"此刻"里
            let base = if e.ghost {
                Rgba::lerp(team, GHOST, 0.6)
            } else if is_shop {
                SHOP_FILL
            } else {
                team
            };
            let flash = if e.ghost {
                0.0
            } else {
                self.flash.get(id).copied().unwrap_or(0.0)
            };
            // 幻象半透明（切片④收尾）：fill alpha ×0.55（DotA 观感——
            // 勘察 5e6e74d；ghost 残影压**色**、幻象压**透明**，正交可
            // 叠加：两者同框各施各的）。headless 光栅与 Bevy 侧同吃
            // Rgba.a——单点缩放零双实现
            let mut fill = Rgba::lerp(base, FLASH, flash * 0.7);
            if e.illusion {
                fill.a = (f32::from(fill.a) * 0.55).round() as u8;
            }
            entities.push(Sprite {
                id: *id,
                kind: e.kind,
                team: e.team,
                world,
                // 斜视档带高度（单位站在坡上屏幕位置随地形抬落）；flat 档
                // project3 对 z 视而不见，等价 world_to_screen
                screen: self.camera.project3(
                    [
                        world[0],
                        world[1],
                        heights::at(&self.heights, world[0], world[1]),
                    ],
                    self.viewport,
                ),
                size_px,
                fill,
                shape: match e.kind {
                    EntityKind::Hero => Shape::Circle,
                    _ => Shape::Square,
                },
                outline: is_self.then_some(SELF_OUTLINE).or(shop_outline),
                hp_frac: if e.max_hp == 0 {
                    0.0
                } else {
                    (e.hp as f32 / e.max_hp as f32).clamp(0.0, 1.0)
                },
                // 小兵不画血条；自己的英雄无论如何都画
                show_hp_bar: is_self || !matches!(e.kind, EntityKind::Melee),
                flash,
                is_self,
                ghost: e.ghost,
                illusion: e.illusion,
                art: art_ix.get(&(e.kind, e.team)).copied(),
            });
        }
        self.last_hp = hp_now;

        let floats = self
            .floats
            .iter()
            .map(|f| {
                let p = self.camera.project3(
                    [
                        f.world[0],
                        f.world[1],
                        heights::at(&self.heights, f.world[0], f.world[1]),
                    ],
                    self.viewport,
                );
                let t = (f.age / FLOAT_LIFE).clamp(0.0, 1.0);
                FloatText {
                    // 上浮 + 略微淡出靠 progress 表达（颜色 alpha 由绘制端处理）
                    screen: [p[0], p[1] - FLOAT_RISE * t],
                    text: f.text.clone(),
                    color: f.color,
                    progress: t,
                }
            })
            .collect();

        let markers = self
            .marks
            .iter()
            .map(|m| Marker {
                world: m.world,
                screen: self.camera.project3(
                    [
                        m.world[0],
                        m.world[1],
                        heights::at(&self.heights, m.world[0], m.world[1]),
                    ],
                    self.viewport,
                ),
                kind: m.kind,
                progress: (m.age / MARKER_LIFE).clamp(0.0, 1.0),
            })
            .collect();

        Scene {
            tick: view.tick,
            camera: self.camera,
            viewport: self.viewport,
            terrain: self.terrain.clone(),
            heights: self.heights.clone(),
            entities,
            ground_items,
            destructibles,
            arts,
            floats,
            markers,
            selection: self.selection.clone(),
            culled,
            game_over: view.winner,
            hero: self.hero,
            me: self.me,
        }
    }

    /// 血条配色（对外暴露，让 bevy 侧和 headless 出图共用一套）
    pub fn hp_colors() -> (Rgba, Rgba) {
        (HP_BACK, HP_FILL)
    }
}

/// 选人期相机锚：**距「卖英雄的店」最近的己方单位所关联的那座酒馆**
/// （锚在酒馆本身——开窗即见可点建筑；己单位只用来挑哪座酒馆：最近
/// 的己方交互代理标出本队的选人区，191 PlayerUnits 语义）。店判据 =
/// 目录条目带非空 name（218 起单位面带名、物品面空串）；确定性：同
/// 视图下 units/shops 序固定、距离平方比较不开方（§5.5）。无英雄店/
/// 无己单位/店不在实体表（迷雾外）= None
fn pick_anchor(view: &ClientView) -> Option<[f32; 2]> {
    // 英雄店位置集（酒馆）
    let taverns: Vec<(f32, f32)> = view
        .shops
        .iter()
        .filter(|(_, es)| es.iter().any(|e| !e.name.is_empty()))
        .filter_map(|(id, _)| {
            view.entities
                .get(id)
                .map(|e| (f32::from(e.x), f32::from(e.y)))
        })
        .collect();
    if taverns.is_empty() {
        return None;
    }
    // (己单位→最近酒馆) 距离平方最小对 → 锚在那座酒馆
    view.units
        .iter()
        .filter_map(|id| {
            view.entities
                .get(id)
                .map(|e| (f32::from(e.x), f32::from(e.y)))
        })
        .flat_map(|(ux, uy)| {
            taverns
                .iter()
                .map(move |&(sx, sy)| ((ux - sx) * (ux - sx) + (uy - sy) * (uy - sy), sx, sy))
        })
        .min_by(|a, b| a.0.partial_cmp(&b.0).expect("距离可比"))
        .map(|(_, sx, sy)| [sx, sy])
}
