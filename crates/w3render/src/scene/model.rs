//! 单位进画面（轨道⑧ R3.2）：**动作码/朝向 → 播哪个序列、从哪一刻、朝哪边站**。
//!
//! # 这一层为什么独立存在
//!
//! 服务器只下发两样东西：[`ActionCode`]（站/走/打/施法）和 16 桶朝向。
//! 「这两样怎么变成一帧画面」是**表现层自由度**——原版引擎、我们、将来的
//! bevy 窗口各自可以做得不一样，但**判断本身**必须只有一份，否则 headless
//! 出图和窗口会各播各的动画。所以这里只有纯函数 + 一张按实体记账的小表，
//! 不碰 GPU、不碰窗口、不碰 MPQ。
//!
//! # 三个约定
//!
//! 1. **动作码只给"语义档"，不定序列名**。同一档在不同模型里的序列名不一样
//!    （`Spell` / `Spell Throw` / `Stand Channel`），所以走**回退链**：
//!    精确名 → 前缀名 → 退到站立。链在 [`Act::names`] 里写死，可测。
//! 2. **朝向桶 = 22.5°**，0 桶朝 +X、逆时针为正（与 `w3proto::facing_bucket`
//!    同一约定）。[`FACING_KEEP`] 不是"朝向 0"，是"这一帧没新朝向"——
//!    静下来别把单位拧回正东，那是穿帮。
//! 3. **时刻由 tick 推**，不读墙钟：`(tick - 动作起点) × 50ms`，循环动作取模、
//!    一次性动作钳在末帧。同一份录像重放两次必须逐像素相同（§5.5 精神）。

use std::collections::BTreeMap;

use w3assets::mdx::{Mdx, Sequence};
use w3formats::w3e::Terrain;
use w3proto::{ActionCode, ClientView, EntityId, EntityKind, FACING_BUCKETS, FACING_KEEP};

use crate::model::{ModelTexture, Placement};

/// 单位 3D impostor（R3 收官）：内容寻址小图光栅 + LRU——窗口侧消费；
/// 供给类型（`ModelProbe`/`ModelSupply`）给宿主装载层用（无窗口依赖）
pub mod impostor;
pub use impostor::{FxSupply, ModelProbe, ModelSupply};

/// 一个 tick 的毫秒数。用常量而不是 `1000 / TICK_RATE_HZ`：整除结果写死
/// 更不容易在某天改 tick 率时被无声截断
pub const TICK_MS: u32 = 1000 / w3proto::TICK_RATE_HZ;

/// 表现层的动作档（服务器只给四档，死亡走实体消失/残影，不在这里）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    Stand,
    Walk,
    Attack,
    Cast,
}

impl Act {
    /// 服务器动作码 → 表现档。**这是唯一的一次映射**，别在渲染处再 match 一遍
    pub fn of(code: ActionCode) -> Self {
        match code {
            ActionCode::Stand => Self::Stand,
            ActionCode::Walk => Self::Walk,
            ActionCode::Attack => Self::Attack,
            ActionCode::Cast => Self::Cast,
        }
    }

    /// 序列名回退链（小写比较，见 [`pick_in`]）。
    ///
    /// 名字取自真语料（3 286 个模型的 SEQS 里出现过的写法）：战3 的施法动画
    /// 叫 `Spell` / `Spell Throw`，不叫 `Cast`；走路有 `Walk Fast`；
    /// 攻击有 `Attack - 1` / `Attack Walk Stand Spin`（山丘之王那种）。
    pub fn names(self) -> &'static [&'static str] {
        match self {
            Self::Stand => &["stand"],
            Self::Walk => &["walk", "walk fast"],
            Self::Attack => &["attack", "attack - 1", "attack walk stand spin"],
            Self::Cast => &["spell", "spell throw", "stand channel"],
        }
    }

    /// 这个档播完是接着播（循环）还是停住。
    ///
    /// 站着（呼吸）和走路（迈步）是周而复始的；攻击、施法是**一次事件**，
    /// 停在收势姿势比突然跳回站立自然。死亡不在此列：它由事件驱动、单次。
    pub fn looping(self) -> bool {
        matches!(self, Self::Stand | Self::Walk)
    }

    /// 退化档：找不到自己该播的序列时播它
    fn fallback(self) -> Self {
        Self::Stand
    }
}

/// 选中并解析好的序列
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeqPick {
    /// 在 `Mdx::sequences` 里的下标
    pub index: usize,
    /// 区间起点（毫秒，模型全局时间）
    pub start: u32,
    /// 区间长度（毫秒；畸形数据按 0）
    pub duration: u32,
    /// 循环还是停在末帧
    pub looping: bool,
}

impl SeqPick {
    /// 动作开始后 `elapsed_ms` 毫秒时，该用哪个模型时刻采样。
    ///
    /// 循环：取模（树的"风摆"、人的"呼吸"都是这样转的）；一次性：钳在末帧
    /// （攻击动画停在收势姿势一定比突然跳回站立自然）。
    pub fn time_at(&self, elapsed_ms: u32) -> f32 {
        if self.duration == 0 {
            return self.start as f32;
        }
        let t = if self.looping {
            elapsed_ms % self.duration
        } else {
            elapsed_ms.min(self.duration)
        };
        (self.start + t) as f32
    }
}

/// 在序列表里挑一个：精确名（不分大小写）→ 前缀名 → 退化到站立 → `None`
///
/// 独立成函数（不吃 `&Mdx`）是为了能在合成序列表上测：真模型的 `Mdx` 太重，
/// 而这条逻辑要覆盖的是"名字怎么匹配"，与几何无关。
pub fn pick_in(sequences: &[Sequence], act: Act) -> Option<SeqPick> {
    pick_names(sequences, act).or_else(|| {
        let fb = act.fallback();
        (fb != act).then(|| pick_names(sequences, fb)).flatten()
    })
}

fn pick_names(sequences: &[Sequence], act: Act) -> Option<SeqPick> {
    let hit = act
        .names()
        .iter()
        .find_map(|want| {
            sequences
                .iter()
                .position(|s| s.name.to_lowercase() == *want)
        })
        .or_else(|| {
            // 前缀回退：`Stand - 2` / `Attack - 1` / `Walk Fast` 这类变体
            sequences.iter().position(|s| {
                let n = s.name.to_lowercase();
                act.names().iter().any(|w| n.starts_with(w))
            })
        })?;
    let s = &sequences[hit];
    Some(SeqPick {
        index: hit,
        start: s.start,
        duration: s.duration_ms(),
        looping: act.looping(),
    })
}

/// 朝向桶 → 弧度（绕 Z，0 = +X，逆时针为正）。`FACING_KEEP` → `None`
pub fn yaw_of(facing: u8) -> Option<f32> {
    if facing == FACING_KEEP {
        return None;
    }
    let bucket = facing % FACING_BUCKETS;
    Some(bucket as f32 * (std::f32::consts::TAU / FACING_BUCKETS as f32))
}

/// 一种单位的模型 + 贴图表（解码在调用方：渲染 crate 不碰 MPQ）
pub struct UnitModel {
    pub mdx: Mdx,
    pub textures: Vec<Option<ModelTexture>>,
}

/// 单位模型库：**rawcode 优先、`(kind, team)` 兜底**两层。
///
/// rawcode 键层（R3.3，第一百三十七刀）吃 131 刀的 `EntityTypes` 下行——
/// 客户端自此知道「这个英雄是哪个单位类型」，逐英雄差异化选型；131 之前
/// （或该实体无类型/类型未装载）落回 `(kind, team)` 档——「同一个 kind 的
/// 十个小兵用同一个模型」正是原版的做法（同族单位本来就同模型）。
#[derive(Default)]
pub struct Bank {
    models: BTreeMap<(EntityKind, u8), UnitModel>,
    /// rawcode 键层：`(rawcode, team)` → 模型（惰性装载，见 CLI 侧）
    typed: BTreeMap<(u32, u8), UnitModel>,
    /// 解析不出模型路径的 kind（诊断用：出图时如实报"这几个档还是色块"）
    missing: Vec<(EntityKind, u8)>,
    /// 装不出模型的 rawcode（诊断 + 惰性装载的"不再重试"标记）
    missing_typed: Vec<u32>,
}

impl Bank {
    pub fn insert(
        &mut self,
        kind: EntityKind,
        team: u8,
        mdx: Mdx,
        textures: Vec<Option<ModelTexture>>,
    ) {
        self.models
            .insert((kind, team), UnitModel { mdx, textures });
    }

    /// rawcode 键层入册（同 rawcode 两队各一档——队伍色走可替换贴图 ID 1）
    pub fn insert_typed(
        &mut self,
        rawcode: u32,
        team: u8,
        mdx: Mdx,
        textures: Vec<Option<ModelTexture>>,
    ) {
        self.typed
            .insert((rawcode, team), UnitModel { mdx, textures });
    }

    pub fn get(&self, kind: EntityKind, team: u8) -> Option<&UnitModel> {
        self.models.get(&(kind, team))
    }

    /// 取型解析（本库唯一取用口）：rawcode 命中优先，缺席/未装载落
    /// `(kind, team)` 档。`rawcode = None/0`（无类型实体或合成局）与
    /// 兜底等价——131 前的调用方行为逐位不变
    pub fn resolve(&self, rawcode: Option<u32>, kind: EntityKind, team: u8) -> Option<&UnitModel> {
        rawcode
            .filter(|&rc| rc != 0)
            .and_then(|rc| self.typed.get(&(rc, team)))
            .or_else(|| self.models.get(&(kind, team)))
    }

    /// [`Self::resolve`] 的带层版：额外告知是否命中 rawcode 层。impostor
    /// 内容寻址键需要「同模型必同键」——两个 rawcode 都落到同一个 kind
    /// 兜底档时应共享缓存，而不是各挂一份
    pub fn resolve_layer(
        &self,
        rawcode: Option<u32>,
        kind: EntityKind,
        team: u8,
    ) -> Option<(bool, &UnitModel)> {
        if let Some(m) = rawcode
            .filter(|&rc| rc != 0)
            .and_then(|rc| self.typed.get(&(rc, team)))
        {
            return Some((true, m));
        }
        self.models.get(&(kind, team)).map(|m| (false, m))
    }

    /// 这个 rawcode 是否已有档（惰性装载方查重：有档或已记缺都不再装）
    pub fn has_typed(&self, rawcode: u32) -> bool {
        self.typed.contains_key(&(rawcode, 0))
            || self.typed.contains_key(&(rawcode, 1))
            || self.missing_typed.contains(&rawcode)
    }

    /// 登记一个"这个档没有模型"的观察（同档只记一次）
    pub fn mark_missing(&mut self, kind: EntityKind, team: u8) {
        if !self.missing.contains(&(kind, team)) {
            self.missing.push((kind, team));
        }
    }

    /// 登记装不出模型的 rawcode（不分队——路径都解不出，两队一起缺）
    pub fn mark_missing_typed(&mut self, rawcode: u32) {
        if !self.missing_typed.contains(&rawcode) {
            self.missing_typed.push(rawcode);
        }
    }

    pub fn missing(&self) -> &[(EntityKind, u8)] {
        &self.missing
    }

    pub fn missing_typed(&self) -> &[u32] {
        &self.missing_typed
    }

    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// rawcode 键层的档数（诊断输出用）
    pub fn len_typed(&self) -> usize {
        self.typed.len()
    }

    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

/// 一个可见单位这一帧该怎么画
pub struct UnitDraw<'a> {
    pub id: EntityId,
    pub mdx: &'a Mdx,
    pub textures: &'a [Option<ModelTexture>],
    pub place: Placement,
    /// 采样时刻（模型时间，毫秒）；`None` = 模型没有可用序列，走绑定姿势
    pub time: Option<f32>,
    pub act: Act,
}

/// 按实体记账：动作起点、当前序列、朝向
struct Track {
    act: Act,
    /// 动作开始的 tick（动作码变化时重置）
    since: u32,
    seq: Option<SeqPick>,
    /// 保持型朝向：`FACING_KEEP` 帧沿用上次的值
    yaw: f32,
}

/// 逐实体动画状态机。**只推进，不绘制**——绘制在调用方（headless 走
/// `terrain3d::render_scene`，窗口走 bevy）。
#[derive(Default)]
pub struct Animator {
    tracks: BTreeMap<EntityId, Track>,
}

impl Animator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tracks(&self) -> usize {
        self.tracks.len()
    }

    /// 逐实体动画决策快照（窗口 impostor 用）：`(id, 动作档, 采样时刻, 朝向)`。
    ///
    /// [`Self::units`] 会借走 Bank——窗口侧缓存/句柄表又要可变借用，两不
    /// 相容；所以给窗口一条**自有数据**的出口：姿态快照不借任何东西，
    /// 模型指针由窗口侧拿快照再回 Bank 解
    pub fn poses<'a>(
        &'a self,
        view: &'a ClientView,
    ) -> impl Iterator<Item = (EntityId, Act, Option<f32>, f32)> + 'a {
        view.entities.keys().filter_map(move |id| {
            let t = self.tracks.get(id)?;
            Some((
                *id,
                t.act,
                t.seq.map(|s| s.time_at(elapsed_ms(t.since, view.tick))),
                t.yaw,
            ))
        })
    }

    /// 推进到 `view.tick`：动作码变了重置起点、朝向桶更新 yaw。
    ///
    /// 视野外的实体直接丢——它们不在画面上，留着只会让这张表随一局无限长。
    /// 重新进视野时动作从 Stand 起，与服务器重发关键帧的语义一致。
    pub fn update(&mut self, view: &ClientView, bank: &Bank) {
        let tick = view.tick;
        for (id, e) in &view.entities {
            let act = Act::of(e.action);
            // 取型走 resolve（R3.3）：rawcode 优先、(kind,team) 兜底
            let pick = |act: Act| {
                bank.resolve(view.rawcode(*id), e.kind, e.team)
                    .and_then(|m| pick_in(&m.mdx.sequences, act))
            };
            let track = self.tracks.entry(*id).or_insert_with(|| Track {
                act,
                since: tick,
                seq: pick(act),
                yaw: 0.0,
            });
            if track.act != act {
                track.act = act;
                track.since = tick;
                track.seq = pick(act);
            }
            if let Some(yaw) = yaw_of(e.facing) {
                track.yaw = yaw;
            }
        }
        if self.tracks.len() > view.entities.len() {
            self.tracks.retain(|id, _| view.entities.contains_key(id));
        }
    }

    /// 这一帧要画的单位摆放。没有模型的实体跳过（调用方退回色块/贴图）
    pub fn units<'a>(
        &'a self,
        view: &ClientView,
        bank: &'a Bank,
        terrain: &Terrain,
    ) -> Vec<UnitDraw<'a>> {
        let mut out = Vec::with_capacity(view.entities.len());
        for (id, e) in &view.entities {
            let Some(model) = bank.resolve(view.rawcode(*id), e.kind, e.team) else {
                continue;
            };
            let Some(track) = self.tracks.get(id) else {
                continue;
            };
            let (x, y) = (e.x as f32, e.y as f32);
            out.push(UnitDraw {
                id: *id,
                mdx: &model.mdx,
                textures: &model.textures,
                place: Placement {
                    at: [x, y, ground_z(terrain, x, y)],
                    yaw: track.yaw,
                    scale: 1.0,
                },
                time: track
                    .seq
                    .map(|s| s.time_at(elapsed_ms(track.since, view.tick))),
                act: track.act,
            });
        }
        out
    }
}

/// 动作已持续多少毫秒
fn elapsed_ms(since: u32, now: u32) -> u32 {
    now.saturating_sub(since).saturating_mul(TICK_MS)
}

/// 地形高度的双线性插值（世界单位）。
///
/// 与 `w3e` 的 tilepoint 网格同一套坐标：格点 `(col,row)` 在世界
/// `(offset_left + col×128, offset_bottom + row×128)`；角点取
/// [`Terrain::z_world_at`]（含层项与坡道半层抬升的三源定案口径）。
fn ground_z(t: &Terrain, x: f32, y: f32) -> f32 {
    const TILE_SIZE: f32 = 128.0;
    if t.width < 2 || t.height < 2 {
        return 0.0;
    }
    let fx = (x - t.offset_left) / TILE_SIZE;
    let fy = (y - t.offset_bottom) / TILE_SIZE;
    let col = (fx.floor().max(0.0) as usize).min(t.width - 2);
    let row = (fy.floor().max(0.0) as usize).min(t.height - 2);
    let u = (fx - col as f32).clamp(0.0, 1.0);
    let v = (fy - row as f32).clamp(0.0, 1.0);
    let z = |c: usize, r: usize| t.z_world_at(c, r);
    let a = z(col, row) * (1.0 - u) + z(col + 1, row) * u;
    let b = z(col, row + 1) * (1.0 - u) + z(col + 1, row + 1) * u;
    a * (1.0 - v) + b * v
}

#[cfg(test)]
mod tests;
