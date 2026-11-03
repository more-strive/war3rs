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

use std::collections::BTreeMap;
use std::sync::Arc;

use w3formats::blp::Texture;
use w3proto::{ClientView, EntityId, EntityKind, GameEvent, PlayerId, Tick};

use crate::camera::{Bounds, Camera};
use crate::color::{self, Rgba, FLASH, GHOST, HP_BACK, HP_FILL, SELF_OUTLINE, TEAM_COLORS};
use crate::terrain::{bake, BakeOptions, TerrainImage};
use w3formats::w3e::Terrain;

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
    /// 只含视野内的实体，按 id 升序（顺序稳定，出图可做逐像素回归）
    pub entities: Vec<Sprite>,
    /// 单位贴图表（`Sprite::art` 的下标指向这里）。空 = 全色块
    pub arts: Vec<Arc<Texture>>,
    pub floats: Vec<FloatText>,
    /// 命令落点标记（最多几条，按产生顺序）
    pub markers: Vec<Marker>,
    /// 当前选中的实体（可以是视野外的：选中一个走出视野的单位不该丢选中）
    pub selection: Option<EntityId>,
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

/// 飘字存活时间（秒）
const FLOAT_LIFE: f32 = 0.9;
/// 命令落点标记存活时间（秒）。比飘字短：它只用来"确认点到了"，
/// 停留太久会被误读成"单位还没走到"
const MARKER_LIFE: f32 = 0.55;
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
    /// 当前选中的实体（输入层写入，绘制层只读）
    pub selection: Option<EntityId>,
    floats: Vec<ActiveFloat>,
    marks: Vec<ActiveMark>,
    flash: BTreeMap<EntityId, f32>,
    last_hp: BTreeMap<EntityId, u32>,
    last_tick: Option<Tick>,
    /// 单位美术：按 (kind, team) 挂贴图（两阵营同图就各挂一份）
    art: BTreeMap<(EntityKind, u8), Arc<Texture>>,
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
            selection: None,
            floats: Vec::new(),
            marks: Vec::new(),
            flash: BTreeMap::new(),
            last_hp: BTreeMap::new(),
            last_tick: None,
            art: BTreeMap::new(),
        }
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

    /// 选中（`None` = 取消选择）。选中视野外的单位也允许：
    /// 命令下达后单位走出视野，选择不该被"看不见"这件事抹掉。
    pub fn select(&mut self, id: Option<EntityId>) {
        self.selection = id;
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
        let Some(hero) = self.hero else { return };
        let Some(e) = view.entities.get(&hero) else {
            return; // 英雄不在视野/已阵亡：镜头留在原地，别乱飞到地图中心
        };
        // 指数收敛用 1-(1-k)^dt 的整数幂近似：dt≈1/60 时与 1-exp(-k·dt) 差异 <1%
        let t = 1.0 - (1.0 - (FOLLOW_RATE * dt).min(0.99)).max(0.0);
        self.camera
            .follow([e.x as f32, e.y as f32], t, self.viewport, &self.bounds);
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
        let view_bounds = self.camera.visible(self.viewport);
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
            let team = TEAM_COLORS[(e.team as usize).min(TEAM_COLORS.len() - 1)];
            let is_self = Some(*id) == self.hero;
            // 残影压向石灰色、不闪烁：它只是记忆，不在"此刻"里
            let base = if e.ghost {
                Rgba::lerp(team, GHOST, 0.6)
            } else {
                team
            };
            let flash = if e.ghost {
                0.0
            } else {
                self.flash.get(id).copied().unwrap_or(0.0)
            };
            entities.push(Sprite {
                id: *id,
                kind: e.kind,
                team: e.team,
                world,
                screen: self.camera.world_to_screen(world, self.viewport),
                size_px,
                fill: Rgba::lerp(base, FLASH, flash * 0.7),
                shape: match e.kind {
                    EntityKind::Hero => Shape::Circle,
                    _ => Shape::Square,
                },
                outline: is_self.then_some(SELF_OUTLINE),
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
                art: art_ix.get(&(e.kind, e.team)).copied(),
            });
        }
        self.last_hp = hp_now;

        let floats = self
            .floats
            .iter()
            .map(|f| {
                let p = self.camera.world_to_screen(f.world, self.viewport);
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
                screen: self.camera.world_to_screen(m.world, self.viewport),
                kind: m.kind,
                progress: (m.age / MARKER_LIFE).clamp(0.0, 1.0),
            })
            .collect();

        Scene {
            tick: view.tick,
            camera: self.camera,
            viewport: self.viewport,
            terrain: self.terrain.clone(),
            entities,
            arts,
            floats,
            markers,
            selection: self.selection,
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

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::{EntityState, Snapshot};

    fn terrain() -> Terrain {
        use w3formats::w3e::TilePoint;
        let n = 33usize; // 32 地块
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

    fn opts() -> BakeOptions {
        BakeOptions {
            px_per_tile: 2,
            shading: false,
        }
    }

    fn ent(id: u32, kind: EntityKind, team: u8, x: i16, y: i16, hp: u32) -> EntityState {
        EntityState {
            id,
            kind,
            team,
            x,
            y,
            hp,
            max_hp: 100,
            ghost: false,
        }
    }

    fn view_with(tick: u32, ents: Vec<EntityState>, events: Vec<GameEvent>) -> ClientView {
        let mut v = ClientView::new();
        v.apply(&w3proto::ServerMsg::Snapshot(Snapshot {
            tick,
            entities: ents,
            events,
        }));
        v
    }

    fn renderer() -> Renderer {
        let t = terrain();
        let mut r = Renderer::new(&t, [1280.0, 720.0], opts());
        // 视野缩到 2048 世界单位宽，便于测剔除
        r.camera = Camera::new([2048.0, 2048.0], 0.625);
        r
    }

    #[test]
    fn scene_contains_visible_entities_sorted_by_id() {
        let mut r = renderer();
        let v = view_with(
            10,
            vec![
                ent(7, EntityKind::Melee, 1, 2048, 2048, 100),
                ent(3, EntityKind::Hero, 0, 2100, 2000, 50),
                ent(5, EntityKind::Ancient, 0, 2000, 2100, 100),
            ],
            vec![],
        );
        let s = r.update(&v, 0.0);
        let ids: Vec<_> = s.entities.iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![3, 5, 7], "按 id 升序，出图才可复现");
    }

    #[test]
    fn offscreen_entities_are_culled_but_counted() {
        let mut r = renderer();
        let v = view_with(
            10,
            vec![
                ent(1, EntityKind::Hero, 0, 2048, 2048, 100),
                ent(2, EntityKind::Hero, 1, 4000, 4000, 100), // 视野外
            ],
            vec![],
        );
        let s = r.update(&v, 0.0);
        assert_eq!(s.entities.len(), 1);
        assert_eq!(s.culled, 1);
        assert!(s.entity(2).is_none());
    }

    #[test]
    fn self_hero_gets_gold_outline() {
        let mut r = renderer();
        r.hero = Some(3);
        r.follow_hero = false;
        let v = view_with(
            10,
            vec![
                ent(3, EntityKind::Hero, 0, 2048, 2048, 100),
                ent(4, EntityKind::Hero, 0, 2100, 2050, 100),
            ],
            vec![],
        );
        let s = r.update(&v, 0.0);
        assert_eq!(s.entity(3).unwrap().outline, Some(SELF_OUTLINE));
        assert!(s.entity(4).unwrap().outline.is_none());
        assert!(s.entity(3).unwrap().is_self);
    }

    #[test]
    fn hp_fraction_is_clamped() {
        let mut r = renderer();
        let mut over = ent(1, EntityKind::Melee, 0, 2048, 2048, 500);
        over.max_hp = 100;
        let mut zero = ent(2, EntityKind::Melee, 0, 2050, 2048, 0);
        zero.max_hp = 0; // 除零保护
        let s = r.update(&view_with(10, vec![over, zero], vec![]), 0.0);
        assert_eq!(s.entity(1).unwrap().hp_frac, 1.0);
        assert_eq!(s.entity(2).unwrap().hp_frac, 0.0);
    }

    #[test]
    fn damage_event_spawns_float_and_flash() {
        let mut r = renderer();
        let v = view_with(
            10,
            vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
            vec![GameEvent::Damage {
                source: 0,
                target: 1,
                amount: 37,
            }],
        );
        let s = r.update(&v, 0.0);
        assert_eq!(s.floats.len(), 1);
        assert_eq!(s.floats[0].text, "-37");
        assert!(s.entity(1).unwrap().flash > 0.9);
    }

    #[test]
    fn repeated_frames_of_same_tick_do_not_duplicate_floats() {
        // 关键帧重发时事件会被再送一遍，飘字不能叠两遍
        let mut r = renderer();
        let v = view_with(
            10,
            vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
            vec![GameEvent::Damage {
                source: 0,
                target: 1,
                amount: 10,
            }],
        );
        r.update(&v, 0.0);
        r.update(&v, 0.0);
        r.update(&v, 0.0);
        let s = r.update(&v, 0.0);
        assert_eq!(s.floats.len(), 1, "同一 tick 只该有一条飘字");
    }

    #[test]
    fn floats_rise_and_expire() {
        let mut r = renderer();
        let v = view_with(
            10,
            vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
            vec![GameEvent::Damage {
                source: 0,
                target: 1,
                amount: 5,
            }],
        );
        let first = r.update(&v, 0.0);
        let y0 = first.floats[0].screen[1];
        let mid = r.tick_effects(&v, FLOAT_LIFE * 0.5);
        assert_eq!(mid.floats.len(), 1);
        assert!(mid.floats[0].screen[1] < y0, "飘字应向上（屏幕 y 减小）");
        let gone = r.tick_effects(&v, FLOAT_LIFE);
        assert!(gone.floats.is_empty(), "超时应消散");
    }

    #[test]
    fn camera_follows_hero_over_frames() {
        let mut r = renderer();
        r.hero = Some(1);
        let start = r.camera.center;
        let v = view_with(
            10,
            vec![ent(1, EntityKind::Hero, 0, 3000, 3000, 100)],
            vec![],
        );
        for _ in 0..120 {
            r.update(&v, 1.0 / 60.0);
        }
        assert!((r.camera.center[0] - start[0]).abs() > 10.0, "相机应当移动");
        // 逐帧收敛到英雄附近（受视野夹取影响，允许半个视野的偏差）
        assert!((r.camera.center[0] - 3000.0).abs() < 400.0);
    }

    #[test]
    fn dead_hero_does_not_teleport_camera_to_map_center() {
        let mut r = renderer();
        r.hero = Some(1);
        r.snap_to([1000.0, 1000.0]);
        let before = r.camera.center;
        // 英雄不在快照里（阵亡被清理）：镜头应原地不动
        let v = view_with(11, vec![], vec![]);
        for _ in 0..30 {
            r.update(&v, 1.0 / 60.0);
        }
        assert_eq!(r.camera.center, before);
    }

    #[test]
    fn game_over_flag_reaches_scene() {
        let mut r = renderer();
        let mut v = view_with(10, vec![], vec![]);
        v.apply(&w3proto::ServerMsg::GameOver { winner: 1 });
        let s = r.update(&v, 0.0);
        assert_eq!(s.game_over, Some(1));
    }

    #[test]
    fn sprite_size_scales_with_zoom() {
        let mut r = renderer();
        r.follow_hero = false;
        let v = view_with(
            10,
            vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
            vec![],
        );
        let a = r.update(&v, 0.0).entity(1).unwrap().size_px;
        r.camera.scale *= 2.0;
        let b = r.update(&v, 0.0).entity(1).unwrap().size_px;
        assert!((b - a * 2.0).abs() < 1e-3, "{a} → {b}");
    }

    #[test]
    fn ghosts_are_dimmed_unflashing_and_unpickable() {
        let mut r = renderer();
        let mut foe = ent(5, EntityKind::Ancient, 1, 2400, 2048, 100);
        foe.ghost = true;
        let v = view_with(
            10,
            vec![ent(3, EntityKind::Hero, 0, 2048, 2048, 100), foe],
            vec![],
        );
        let s = r.update(&v, 0.0);
        let ghost = s.entity(5).unwrap();
        assert!(ghost.ghost);
        // 压向石灰色：残影的填充色必须与实况阵营色不同
        assert_ne!(ghost.fill, TEAM_COLORS[1]);
        // 闪烁表里就算有它也显示不出：残影不参与"此刻"的任何动画
        r.flash.insert(5, 1.0);
        let s = r.update(&v, 0.0);
        assert_eq!(s.entity(5).unwrap().flash, 0.0);
        assert_eq!(s.entity(3).unwrap().flash, 0.0);
        // 点在残影正中也选不中
        assert_eq!(s.pick(ghost.screen), None);
    }

    #[test]
    fn art_table_maps_kinds_to_stable_indices() {
        let mut r = renderer();
        // 乱序塞入，BTreeMap 落位后下标仍按 (kind, team) 有序
        r.set_art(EntityKind::Melee, 1, art_tex(1));
        r.set_art(EntityKind::Ancient, 1, art_tex(2));
        r.set_art(EntityKind::Hero, 0, art_tex(3));
        let v = view_with(
            10,
            vec![
                ent(3, EntityKind::Hero, 0, 2048, 2048, 100),
                ent(5, EntityKind::Melee, 1, 2100, 2100, 100),
                ent(7, EntityKind::Melee, 0, 2000, 2000, 100), // 无美术：英雄方小兵没配图
            ],
            vec![],
        );
        let s = r.update(&v, 0.0);
        // (Ancient,1)=0, (Hero,0)=1, (Melee,1)=2 —— 与塞入顺序无关
        assert_eq!(s.arts.len(), 3);
        assert_eq!(s.entity(3).unwrap().art, Some(1));
        assert_eq!(s.entity(5).unwrap().art, Some(2));
        assert_eq!(s.entity(7).unwrap().art, None, "没配图的单位回退色块");
        // 索引能取回对应贴图（值 = 贴图灰度标号）
        let hero_tex = s.entity(3).unwrap().art.unwrap() as usize;
        assert_eq!(s.arts[hero_tex].rgba[1], 3);
    }

    /// 2×2 单色贴图，G 通道带标号便于断言
    fn art_tex(tag: u8) -> w3formats::blp::Texture {
        w3formats::blp::Texture {
            width: 2,
            height: 2,
            rgba: [255u8, tag, 255, 255].repeat(4),
        }
    }

    #[test]
    fn scene_is_deterministic_for_same_input() {
        let mk = || {
            let mut r = renderer();
            r.hero = Some(1);
            let v = view_with(
                10,
                vec![
                    ent(1, EntityKind::Hero, 0, 2048, 2048, 80),
                    ent(2, EntityKind::Melee, 1, 2100, 2100, 30),
                ],
                vec![GameEvent::Damage {
                    source: 1,
                    target: 2,
                    amount: 12,
                }],
            );
            r.update(&v, 1.0 / 60.0)
        };
        assert_eq!(mk(), mk());
    }
}
