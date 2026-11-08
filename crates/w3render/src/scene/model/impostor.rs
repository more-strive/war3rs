//! 单位 3D impostor（轨道⑧ R3 收官）：把一个 MDX 模型光栅成一张小图，
//! 实时窗口当 2D 精灵摆——「模型 × 动作 × 动画帧桶 × 朝向桶」内容寻址。
//!
//! # 为什么是 impostor 而不是 Bevy 3D 管线
//!
//! 3D 帧的渲染栈（[`crate::model::place`] 软光栅 + `Pose` 蒙皮 + mip 贴图链）
//! 已在离线 `render --3d` 路径整链验证（397 模型语料锁）。本模块把它拆成
//! 「一张小图」的粒度接进窗口：窗口保持纯 2D 精灵管线（不开 bevy 3D 特性，
//! 编译预算不变），3D 观感由缓存里的小图承担。
//!
//! # 内容寻址缓存
//!
//! 同键必同图：时间量化到帧桶（[`FRAME_BUCKET_MS`]）、朝向量化回 16 桶、
//! 渲染只吃键不吃原始值——于是「十个小兵同模型同帧同向」只光栅一次，
//! 键的一生只上传 GPU 一次。变焦不失效：光栅基准分辨率（[`REF_SCALE`]
//! 像素/世界单位）与显示缩放（窗口相机）解耦，显示侧等比缩放即可。
//!
//! # 相机对齐
//!
//! 窗口的 2D 相机是正俯视（screen_x = +x、screen 上方 = 世界 +y 北），
//! impostor 用 [`VIEW_YAW_DEG`] = 90° 的斜俯视 `View`：right 恰为 +x、
//! up 恰为「北 + 抬头」——模型立足点钉在 2D 屏幕位上，朝向与世界 yaw
//! 连贯（与离线帧同一套 yaw_of 桶语义）。

use std::collections::HashMap;
use std::sync::Arc;

use w3assets::mdx::Mdx;
use w3proto::EntityKind;

use super::Act;
use crate::color::Rgba;
use crate::model::{
    place, Blend, LayerState, ModelTexture, Placement, Screen, Target, Vertex, View,
};

/// rawcode 惰性装载探针：`(rawcode, team)` → 模型 + 可替换贴图已解好的
/// 纹理表。`None` = 装不出（窗口侧记缺不再重试）。装载在宿主外
/// （w3cli 的 `watch_models` 层）——本 crate 不碰 MPQ/w3objdata，
/// 与 IconProbe/NameProbe 同一探针纪律
pub type ModelProbe =
    Arc<dyn Fn(u32, u8) -> Option<(Mdx, Vec<Option<ModelTexture>>)> + Send + Sync>;

/// 逐 rawcode 影宽探针（宿主 → 窗口）：unitUI.slk `shadowW` 真值
/// （世界单位，ADR-0015 定案的逐单位影参数）；`None` = 查不到（影列
/// 缺席/无 GameData）→ 该单位无影。与影**贴图**独立——贴图是全局
/// 径向渐变斑（供给期一张），宽是逐单位真值（进 [`ImpostorKey`]）
pub type ShadowWProbe = Arc<dyn Fn(u32) -> Option<f32> + Send + Sync>;

/// 逐 rawcode 选择圈半径探针（宿主 → 窗口）：`collision × scale` 真值
/// （世界单位，ADR-0015 选择圈半定案；建筑族/查无 = `None` → 消费面
/// 视觉启发式回退）。与 [`ShadowWProbe`] 同构——objdata 侧
/// `GameData::unit_selection_radius` 供数
pub type SelectionRProbe = Arc<dyn Fn(u32) -> Option<f32> + Send + Sync>;

/// 事件特效供给（宿主 → 窗口，278）：两档特效模型（缺席降级）。
/// 定义在默认档（与 ModelSupply 同理——宿主装载层无窗口依赖）
#[derive(Default)]
pub struct FxSupply {
    /// 命中火花（Damage 事件触发）
    pub hit: Option<(Mdx, Vec<Option<ModelTexture>>)>,
    /// 死亡消散（Died 事件触发）
    pub death: Option<(Mdx, Vec<Option<ModelTexture>>)>,
}

/// 单位 3D 模型供给（宿主 → 窗口）：kind 档种子 + rawcode 惰性探针 + 圆影
pub struct ModelSupply {
    /// `(kind, team)` 兜底档种子，开窗即入 Bank——与 2D 美术表同六档
    /// （Paladin/DemonHunter/Footman/TreeOfEternity × 两队）
    pub seeds: Vec<(EntityKind, u8, Mdx, Vec<Option<ModelTexture>>)>,
    /// 首见 rawcode 惰性装载（两队都装不出才记缺）
    pub probe: ModelProbe,
    /// 单位圆影贴图（`Textures\Shadow.blp` 径向渐变）；`None` = 无影降级
    pub shadow: Option<ModelTexture>,
    /// 逐 rawcode 影宽探针（[`ShadowWProbe`]）；`None` = 无逐单位数据
    /// （全部单位无影降级——真值缺数据比伪造常量诚实）
    pub shadow_w: Option<ShadowWProbe>,
    /// 逐 rawcode 选择圈半径探针（[`SelectionRProbe`]）；`None` = 全部
    /// 单位走视觉启发式回退（真值缺数据比伪造常量诚实）
    pub selection_r: Option<SelectionRProbe>,
    /// 事件特效对（278）：缺席 = 无特效降级
    pub fx: FxSupply,
}

/// 视图方位角：90° 时 `View::right` = 世界 +x（屏幕右）、`up` = 北+抬头，
/// 与 [`crate::camera::Camera`] 的屏幕轴一一对应（推导见模块注释）
pub const VIEW_YAW_DEG: f32 = 90.0;
/// 俯角：与离线 `terrain3d::Options` 默认档（52°）同款观感
pub const VIEW_PITCH_DEG: f32 = 52.0;

/// 光栅画布。256 世界单位见方、立足点偏下方——覆不住的特大型模型
/// （冰龙翼展级）边缘裁掉，v1 接受（记档余量：按模型包围盒定画布）
pub const CANVAS_W: u32 = 256;
pub const CANVAS_H: u32 = 256;
/// 模型立足点（模型原点的投影像素）。`Placement.at = [0,0,0]` 时模型
/// 原点投影到视空间 (0,0)，映射后恰为 `(Screen.ox, Screen.oy)`——
/// 所以这个常量同时是取景参数与锚点，一处定义两处用
pub const FEET: [f32; 2] = [128.0, 232.0];

/// 光栅基准分辨率：1 像素 = 1 世界单位。默认相机 0.5 px/单位时显示侧
/// 2:1 缩小（顺带抗锯齿），最大变焦 4.0 时 4:1 放大（模糊可接受）
pub const REF_SCALE: f32 = 1.0;

/// 动画帧桶：与服务器 tick 同率（20fps=50ms）——桶内复用同一张图，
/// 光栅成本 = 互异键数 × 桶频，与实体数解耦（284 起 10fps→20fps：
/// 互异帧翻倍仍受 LRU 界，观感从「顿」到「顺」）
pub const FRAME_BUCKET_MS: u32 = 50;

/// 缓存上限。192 × 256KB = 48MB 峰值预算；实际只驻留「当前画面用到的
/// 互异键」，兵线局常态远低于此
pub const CACHE_CAP: usize = 192;

/// 一桶朝向的弧度（16 桶 × 22.5°，与 `w3proto::FACING_BUCKETS` 同约定）
const YAW_STEP: f32 = std::f32::consts::TAU / 16.0;

/// 一次性特效档（278 事件特效 v1）：命中火花 / 死亡消散。与单位档
/// 分键（同一 impostor 缓存里互不相撞）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FxKind {
    Hit,
    Death,
}

/// 模型档标识：[`super::Bank`] 两层取型的镜像（rawcode 命中层 / kind 兜底层）；
/// `Fx` = 事件特效（不走 Bank，瞬态渲染）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ModelRef {
    Typed(u32, u8),
    Kind(EntityKind, u8),
    Fx(FxKind),
}

/// 内容寻址键。同键必同图——`render` 只吃键，不吃键外任何值
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImpostorKey {
    pub model: ModelRef,
    /// [`Act`] 档位（见 [`act_index`]）
    pub act: u8,
    /// 动画帧桶；`None` = 模型没有可用序列（绑定姿势）
    pub frame: Option<u32>,
    /// 朝向桶（yaw 量化回 16 桶——`FACING_KEEP` 保持的旧值天然落回原桶）
    pub yaw_bucket: u8,
    /// 单位影宽（unitUI.slk `shadowW` 真值，世界单位，四舍五入进键；
    /// 0 = 无影）。**影烘在光栅图里，半径必须进键**——不同单位的影
    /// 尺寸不同（ADR-0015 定案：逐单位手调美术参数），键不带径会
    /// 串单位。特效档恒 0（不走影）
    pub shadow_w: u16,
}

/// [`Act`] 的稳定序号（键存 u8 不存枚举，Hash 直接可用）
pub fn act_index(act: Act) -> u8 {
    match act {
        Act::Stand => 0,
        Act::Walk => 1,
        Act::Attack => 2,
        Act::Cast => 3,
    }
}

/// 把 [`super::Animator`] 给的连续 yaw 量化回 16 桶。Animator 的 yaw 本就
/// 来自桶（`yaw_of`），这里取整回去——保持帧（`FACING_KEEP`）的旧值也
/// 是桶的倍数，无损往返
pub fn yaw_bucket(yaw: f32) -> u8 {
    let q = (yaw / YAW_STEP).round() as i32;
    q.rem_euclid(16) as u8
}

/// 由一帧的动画决策产键。`time_ms` 是 [`super::SeqPick::time_at`] 的采样
/// 时刻（循环动作已取模、一次性动作已钳尾帧）；`shadow_w` 是单位影宽
/// 真值（世界单位，0 = 无影——见 [`ImpostorKey::shadow_w`]）
pub fn key(
    model: ModelRef,
    act: Act,
    time_ms: Option<f32>,
    yaw: f32,
    shadow_w: u16,
) -> ImpostorKey {
    ImpostorKey {
        model,
        act: act_index(act),
        frame: time_ms.map(|t| (t / FRAME_BUCKET_MS as f32).floor().max(0.0) as u32),
        yaw_bucket: yaw_bucket(yaw),
        shadow_w,
    }
}

/// 一张光栅成品（RGBA，直 alpha、sRGB 字节——与 BLP 同通道约定，
/// 窗口按 `Rgba8UnormSrgb` 直传）。尺寸即 [`CANVAS_W`]×[`CANVAS_H`]，
/// 立足点即 [`FEET`]
pub struct Impostor {
    pub rgba: Vec<u8>,
}

/// 地面圆影：±`r`（＝键内 [`ImpostorKey::shadow_w`] 真值的一半，世界
/// 单位）的 XY 平面 quad 经同一 View/Screen 投影，在模型之前画进画布
/// （模型不透明趟随后覆盖重叠区）。离线整图路径同款语义（terrain3d 的
/// shadow 批：径向渐变贴图 × Alpha 混合 × 满层 alpha）。
///
/// **ADR-0015 首案定案（2026-11-07）**：影宽是逐单位手调美术参数
/// （unitUI.slk `shadowW`，footman 140 / knight 190 / paladin 170），
/// 原「固定 34 圆盘」与其双份常量 `SHADOW_RADIUS` 一并退役——34 恰是
/// 近战 31/32 碰撞的巧合量级，当年「步兵英雄观感一样大」的观察即来源
/// 于此。大影（W>256）会被画布裁边——与「冰龙翼展级模型」同一画布
/// 余量族，v1 接受
fn draw_shadow(target: &mut Target, view: &View, screen: Screen, tex: &ModelTexture, r: f32) {
    let corners = [[-r, -r], [r, -r], [r, r], [-r, r]];
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let pts: Vec<[f32; 2]> = corners
        .iter()
        .map(|&[x, y]| {
            let v = view.project([x, y, 0.0]);
            [
                v[0] * screen.scale + screen.ox,
                screen.oy - v[1] * screen.scale,
            ]
        })
        .collect();
    let st = LayerState {
        blend: Blend::Alpha,
        alpha: 1.0,
        two_sided: true,
        unshaded: true,
        depth_test: false,
        depth_write: false,
        ..Default::default()
    };
    let v = |i: usize| Vertex {
        x: pts[i][0],
        y: pts[i][1],
        z: 0.0,
        u: uvs[i][0],
        v: uvs[i][1],
        shade: 1.0,
        a: 1.0,
    };
    target.triangle([v(0), v(1), v(2)], tex, st);
    target.triangle([v(0), v(2), v(3)], tex, st);
}

/// 光栅一个键（带地面圆影——`shadow` 为 `None` 或键内 `shadow_w`=0 时
/// 无影，供测试/降级）。时间由键的帧桶反推（桶起点），朝向由键的桶
/// 反推——**只吃键**是「同键必同图」的结构保证；影宽是逐单位真值，
/// 在键内（键不带径会串单位——ADR-0015 逐单位影定案的缓存约束）；
/// 影**贴图**是供给期定死的全局事实，不进键
pub fn render(
    key: &ImpostorKey,
    mdx: &Mdx,
    textures: &[Option<ModelTexture>],
    shadow: Option<&ModelTexture>,
) -> Impostor {
    let yaw = key.yaw_bucket as f32 * YAW_STEP;
    let time = key.frame.map(|f| f as f32 * FRAME_BUCKET_MS as f32);
    let mut target = Target::new(CANVAS_W, CANVAS_H, Rgba::rgba(0, 0, 0, 0));
    let view = View::new(VIEW_YAW_DEG, VIEW_PITCH_DEG);
    let screen = Screen {
        scale: REF_SCALE,
        ox: FEET[0],
        oy: FEET[1],
    };
    if let (Some(tex), false) = (shadow, key.shadow_w == 0) {
        draw_shadow(&mut target, &view, screen, tex, key.shadow_w as f32 * 0.5);
    }
    place::draw(
        &mut target,
        &view,
        Some(screen),
        mdx,
        textures,
        Placement {
            at: [0.0, 0.0, 0.0],
            yaw,
            scale: 1.0,
        },
        time,
        true,
    );
    Impostor { rgba: target.rgba }
}

/// LRU 缓存。窗口每帧 `get` 命中即零光栅零上传；未命中才 `render`+`put`。
/// 逐出的键进 [`Self::take_evicted`] 待领——消费方（窗口）据此同步摘除
/// GPU 句柄，缓存与句柄表同寿命
pub struct ImpostorCache {
    cap: usize,
    gen: u64,
    slots: HashMap<ImpostorKey, Slot>,
    evicted: Vec<ImpostorKey>,
}

struct Slot {
    im: Impostor,
    last: u64,
}

impl ImpostorCache {
    pub fn new() -> Self {
        Self::with_cap(CACHE_CAP)
    }

    pub fn with_cap(cap: usize) -> Self {
        Self {
            cap,
            gen: 0,
            slots: HashMap::new(),
            evicted: Vec::new(),
        }
    }

    /// 取图并刷新 LRU 时钟
    pub fn get(&mut self, key: &ImpostorKey) -> Option<&Impostor> {
        self.gen += 1;
        let gen = self.gen;
        let slot = self.slots.get_mut(key)?;
        slot.last = gen;
        Some(&slot.im)
    }

    /// 入册（超容量逐出最久未用键，进待领清单）
    pub fn put(&mut self, key: ImpostorKey, im: Impostor) {
        if self.cap == 0 {
            return;
        }
        self.gen += 1;
        let gen = self.gen;
        if self.slots.len() >= self.cap && !self.slots.contains_key(&key) {
            let victim = self
                .slots
                .iter()
                .min_by_key(|(_, s)| s.last)
                .map(|(k, _)| *k);
            if let Some(v) = victim {
                self.slots.remove(&v);
                self.evicted.push(v);
            }
        }
        self.slots.insert(key, Slot { im, last: gen });
    }

    /// 领走自上次以来被逐出的键（一次性清空）
    pub fn take_evicted(&mut self) -> Vec<ImpostorKey> {
        std::mem::take(&mut self.evicted)
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

impl Default for ImpostorCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
