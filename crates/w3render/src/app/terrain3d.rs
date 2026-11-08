//! GPU 地形窗口面（W7 / ADR-0016 c 路线）：把 [`crate::terrain3d`] 的世界
//! 坐标几何变成 bevy 3D 实体，连同斜视相机、动态水面、岸浪、装饰物一起
//! 进同一扇实时窗口。本文件只留供给/运行时数据与实体标记（声明面），
//! 行为按职责分居子模块：
//!
//! - [`boot`]：一次性装配（双相机/地形/装饰物/圆影/水面/岸浪/共享几何）
//! - [`units`]：单位表现（billboard/贴花/血条/选中盘/落点标记）
//! - [`frame`]：逐帧驱动（水面换帧 + 岸浪切桶 + 相机跟随）
//! - [`pick`]：指针反馈（悬停圈/瞄准圈）
//! - [`mat`]：GPU 资产装配（Mesh/Image/unlit 材质 + 材质缓存）
//! - [`ground`]：地面几何查询（高度/法线/贴坡 Transform）
//!
//! # 相机分工（双机合成）
//!
//! - **Camera3d**（order 0，只看 layer 1）：正交斜视（yaw 90 / pitch 52，
//!   与 impostor 画布同一基——billboard 与地形天然同视角），画地形/水面/
//!   岸浪/装饰物/单位板/贴花。`ScalingMode::WindowSize(1.0)` + 每帧
//!   `projection.scale = 1/相机scale`，与 2D 档 [`super::sync::sync_camera`]
//!   同一套缩放语义（scale = 每世界单位像素数）。
//! - **Camera2d**（order 1，不清屏，`IsDefaultUiCamera`）：恒等像素档
//!   （平移 0 / scale 1）——bevy_ui 与像素空間精灵（血条）全在这里。
//!   `RenderLayers` 把两个世界隔开：3D 内容挂 layer 1，UI/精灵留默认
//!   layer 0，谁也看不见谁。
//!
//! # 单位的表现形态
//!
//! - 有模型（R3 供给命中）：**billboard 板**——吃 [`super::models::impostor_for`]
//!   的同一张画布图（只读复用，不改圆影窗的缓存纪律），四脚锚定立于地面高度，
//!   深度测试参与遮挡。
//! - 无模型：地面色盘贴花（降级观感，等模型供给补位）。
//! - 选中盘/金盘/悬停圈/瞄准圈/落点标记：**地面贴花**（1×1 quad 复用 +
//!   Transform 缩放），按地形法线贴坡（[`ground::decal_transform`]），
//!   抬升按层排（marker 1.0 < 悬停 2.0 < 选中 2.5 < 金盘 3.0，世界单位）。
//! - 血条：像素空間 Sprite（2D 恒等相机），锚在实体投影点上方。
//!
//! # 动起来的两样东西
//!
//! - 水面：几何静止，帧贴图逐桶换材质（全部帧材 boot 预建，运行期零上传）。
//! - 岸浪：boot 期 [`crate::terrain3d::gpu::shore_frames`] 按帧桶烘好的
//!   真 3D 粒子面片，运行期只切 `Visibility`。
//!
//! 事件特效（圆影窗的 app/fx.rs）在 3D 档**不注册**——该窗在途，本刀
//! 不碰它的文件；fx billboard 降级记余量（ADR-0016）。

mod boot;
mod frame;
mod ground;
mod mat;
mod pick;
mod units;

pub(crate) use boot::boot_3d;
pub(crate) use frame::{advance_water, refresh_props_3d, sync_camera_3d};
pub(crate) use pick::{refresh_aim_3d, refresh_hover_3d};
pub(crate) use units::sync_units_3d;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

use bevy::prelude::*;

use w3formats::w3e::Terrain;

use crate::model::{Fog, ModelTexture};
use crate::shore::ShoreArt;
use crate::terrain3d::gpu::{PropInstance, PropModel};
use crate::terrain_art::TileArt;
use crate::water_art::WaterArt;

/// 供给（宿主 w3cli 装载，路径解析/归档读取全在工具层——crate 不碰 MPQ
/// 的边界从 R1 未破）。`Some` = 窗口走 GPU 3D 档。
pub struct Terrain3dSupply {
    pub terrain: Arc<Terrain>,
    /// 地表贴图页；`None` = 程序配色降级
    pub tiles: Option<TileArt>,
    /// 真贴图水面（帧序列）；`None` = 深度分档程序配色
    pub water: Option<WaterArt>,
    /// 岸浪（三型纯粒子模型 + 摆放点）；`None` = 不画浪
    pub shore: Option<ShoreArt>,
    /// 圆影贴图（`Textures\Shadow.blp`）；装饰物影层共用
    pub shadow: Option<ModelTexture>,
    /// 装饰物模型（崖面模型由宿主折进同一通道）
    pub props: Vec<PropModel>,
    pub instances: Vec<PropInstance>,
    /// 距离雾（w3i）：v1 只取色当窗口清屏色（距离雾本身记余量）
    pub fog: Option<Fog>,
    /// 崖面 tile 挖地面（宿主已把崖面模型折进 props 时应同步为 true）
    pub cliffs: bool,
}

/// 3D 档运行时（挂在 Viewer 上，与 ModelRt 同寿命）
pub(crate) struct Terrain3dRt {
    /// 真贴图水面（实体 + 全帧材质 + 帧表）；`None` = 程序配色或无水
    water: Option<WaterRt>,
    /// 岸浪桶数（0 = 无岸浪）；桶宽在 [`crate::terrain3d::gpu::shore_frames`]
    shore_buckets: usize,
    shore_bucket_ms: f32,
    /// 地图钟（毫秒，显示层墙钟——水面/岸浪帧推进用）
    elapsed_ms: f32,
    billboard_mesh: Handle<Mesh>,
    decal_mesh: Handle<Mesh>,
    circle_image: Handle<Image>,
    /// billboard 材质缓存：键 = (画布图, 染色档)
    billboard_mats: HashMap<(Handle<Image>, u8), Handle<StandardMaterial>>,
    /// 贴花材质缓存：键 = [r, g, b, alpha 量化 0..=16]
    decal_mats: HashMap<[u8; 5], Handle<StandardMaterial>>,
    aim_mat_point: Handle<StandardMaterial>,
    aim_mat_unit: Handle<StandardMaterial>,
    /// 装饰物重烘态（G3 渲染腿）：模型/摆放底表 + 已烘焙实体清单 +
    /// 死亡签名（`u64::MAX` = 未烘焙——首帧必烘）。死亡增量变化才重烘
    props: Vec<PropModel>,
    instances: Vec<PropInstance>,
    prop_entities: Vec<Entity>,
    dead_sig: u64,
    /// 圆影贴图（影批随活体重算时用）
    shadow: Option<crate::model::ModelTexture>,
}

struct WaterRt {
    entity: Entity,
    mats: Vec<Handle<StandardMaterial>>,
    art: WaterArt,
}

/// 逐帧重建的 3D 世界内容（billboard/贴花/血条）统一标记
#[derive(Component)]
pub(crate) struct Ephemeral3d;

/// 静态地形网格（boot 一次，之后不动）
#[derive(Component)]
struct Terrain3d;

/// 装饰物烘焙批次（死亡签名变化时整体重烘——G3 渲染腿）
#[derive(Component)]
pub(crate) struct PropBaked;

/// 真贴图水面实体（advance_water 换材质）
#[derive(Component)]
pub(crate) struct Water3d;

/// 岸浪一桶（advance_water 切可见性）
#[derive(Component)]
pub(crate) struct Shore3d {
    bucket: usize,
}

/// 悬停光圈贴花（boot 挂、逐帧刷新）
#[derive(Component)]
pub(crate) struct Hover3d;

/// 瞄准圈贴花（同上）
#[derive(Component)]
pub(crate) struct Aim3d;

/// billboard 染色档（ghost/幻象与 2D 档同款常量）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tint3d {
    Plain,
    Ghost,
    Illusion,
}

impl Tint3d {
    fn key(self) -> u8 {
        match self {
            Self::Plain => 0,
            Self::Ghost => 1,
            Self::Illusion => 2,
        }
    }

    fn alpha(self) -> f32 {
        match self {
            Self::Plain => 1.0,
            Self::Ghost => 0.55,
            Self::Illusion => 0.60,
        }
    }
}

/// 贴花抬升阶梯（世界单位）：marker 贴最地，金盘最上——同 2D 档的
/// z 阶梯（268）换算到真实深度。斜视 + 坡度下小抬升不可见，共面打架可见
const LIFT_MARKER: f32 = 1.0;
const LIFT_HOVER: f32 = 2.0;
const LIFT_SELECT: f32 = 2.5;
const LIFT_SELF: f32 = 3.0;
/// 过渡层抬升（与基准地面分层）
const LIFT_OVERLAY: f32 = 1.0;
