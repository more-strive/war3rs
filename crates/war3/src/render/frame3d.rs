//! 正式 RenderFrame 数据组合层：Terrain → Model → HUD **固定绘制序**，
//! 单一 encoder/单一帧目标；纯组合面——不持游戏状态、不推进主链
//! （动画时间值由调用方供给，本层不持钟）。
//!
//! 证据链（全部既有 E-ID，零新取证）：
//! - **E-0212 刀15**：terrain_gpu 结构化绘制输入+诊断编码——本层只组合
//!   其 `draw` 面；空地形拒绝门=`TerrainGpu::new` 上游既有面（组合层
//!   无从挂接空地形——`Frame3dError::Terrain` 为 draw 面传播位）。
//! - **E-0235 刀2/3/10**：model3d 静态绑定姿态+纹理化（replaceable≠0
//!   灰部件=刀3 设计，texture_slot=None 合法缺席）+CPU 蒙皮动画面
//!   （`render_animated`，时间值调用方供给）。
//! - **E-0216 事实①④**：呈现环合成序 clear→内容→present——本层三 pass
//!   同形：清屏恒在首 pass（无地形=清屏空 pass），模型/HUD pass `Load`
//!   追加。
//! - **E-0300 增补三 L7**：`TerrainLayer::Geoset`——地面 tile 纹理游程带
//!   （`terrain_geoset_gpu`：批发射顶点流+逐条目纹理绑定+FUN_6f705090 直绘
//!   形）+可选覆盖层同 pass 序（E-0268 面② `FUN_6f736980` 四段序 ①→③）；
//!   顶点=世界坐标，矩阵经层自身 `write_view_proj` 承载（帧相机=结构化
//!   拒）；未闭合输入=层构造期显式给定，不注入缺省。
//! - **E-0135 / ADR-0002 §3+审定点②**：WARP 离屏验证+双 run 字节级稳定
//!   口径（验收=组合帧逐位稳定+层间覆盖序字节判别，见
//!   `tests/render_frame3d.rs`）。
//!
//! 固定绘制序（层间序恒定，不随调用方变化；层内序=各层既有序——terrain
//! 索引序/model 部件序/HUD painter 序）：
//!
//! 1. **pass1 地形**：恒 `Clear(clear)` 开帧；无地形=清屏空 pass（清屏
//!    语义与层数无关，帧字节确定性面）。地形层见 [`TerrainLayer`]：
//!    诊断管线（NDC/相机变体）或纹理化管线（E-0252 纹理面验证承载）。
//! 2. **pass2 模型**：`Load` + 深度清 1.0（[`Model3dRenderer::render`]
//!    既有独立 pass 面）；无模型=跳过。世界模型层（`world_models` 槽）
//!    继承 pass1 地形深度（`Load`，无地形时即首清 1.0）共享深度缓冲
//!    （E-0268 面②/面⑤：帧内一次清屏，地形/模型/叠层共用深度）。
//! 3. **叠层带**（SPLAT-W2·E-0268 增补 B 站序＋SPLAT-W3/W4·E-0300 增补（SPLAT-EV）
//!    F／G／H×增补十 A／B 全七站提交面）：`RenderFrame::splats` 在场时按已证站序
//!    （19 UberSplat→3 影回退 sub1→8 类 2→17 类 3→4 影回退 sub2 水上→7 选圈类 1→
//!    21 单槽站）出站发射清单入 `FrameOutcome::splat_stations`，并同源逐站逐槽出
//!    提交记录入 `FrameOutcome::splat_draws`（顶点/索引计数、色带、纹理身份、已核证
//!    设备态）＋不合法/越界槽的 `splat_skips`。挂接 GPU 输入时同源绘制。带地形
//!    投影的帧按 E-0268 增补 A/B 插入层 2（在 19 和 3 之间）与水面 14（在
//!    17 和 4 之间），消耗地形和世界模型共用的深度。
//! 4. **pass3 HUD**：`Load`（[`GpuUiRenderer::render_list_to_view`] 直绘
//!    面）；空 DrawList 合法（gpu_ui 空列表短路，pass 结构保持）。
//!
//! 结构化失败面（全部 CPU 前置检，**编码前拒——失败帧零 GPU 提交**）：
//! - 格式失配：目标视图≠帧格式（`TargetFormatMismatch`）；地形/模型层
//!   管线格式≠帧格式（`LayerFormatMismatch`，层身份
//!   [`FrameLayer`]）；HUD 管线为本层持有（构造时绑定帧格式，不变式）。
//! - 缺模型：`ModelSlot::RequiredMissing`＝帧契约要求模型层而渲染器缺席
//!   （装载失败上抛面）→ `ModelMissing`。
//! - 空模型：挂接但零部件/零索引（`ModelEmpty`）。
//! - 模型缺纹理：部件 `texture_slot=Some(s)` 越界载荷表
//!   （`ModelTextureMissing`）——**帧级检不静默白贴图回退**；renderer
//!   内灰阶回退仅对**未提供队色输入**的 replaceable 部件（E-0235 刀3 设计；
//!   e0279 增补（SPLAT-EV）B 节 TEAMCOLOR-W 消费，2026-12-06：replaceable==1/2
//!   且建网格带队色输入 [`ModelMesh::build_with_team`] ⇒ 对应队色槽〔匹配键
//!   字节背书〕，无输入与其余 replaceable 值维持灰阶——两层语义不混淆）。
//! - HUD 缺纹理：quad 纹理下标越界纹理表（`HudTextureMissing`——
//!   gpu_ui 绑定面同款检前置复演，编码期不再可失败）。
//! - 空 terrain 的拒绝在 `TerrainGpu::new` 上游门（既有
//!   `TerrainGpuError::EmptyTerrain`，测试锁链演示）。
//!
//! Pending（未证不实现，沿各层登记沿留——本层不添加默认行为）：光照、
//! 剔除/绕序、材质混合（AlphaMode 方程）、地形纹理链路的 cliff/水面/层环
//! 三带与相机投影（地面游程带=`Geoset` 槽，未闭合输入显式给定）、裁剪。
//! 诊断编码色是验证面编码，**不是原版地形/模型外观**。相机接口仅接显式矩阵；
//! 域→矩阵写方未闭合，客户端未接该接口，不生成替代相机公式。

use crate::render::frame_splat::{SplatFrame, SplatStation};
use crate::render::frameui::{DrawList, FrameRenderError, MAX_QUADS_PER_BATCH};
use crate::render::gpu_ui::GpuUiRenderer;
use crate::render::model3d::Model3dRenderer;
use crate::render::splat_draw::{SplatDrawSkip, SplatDrawSummary};
use crate::render::splat_pass::{SplatGpuPass, SplatPassError};
use crate::render::terrain_cliff_model::TextureKey;
use crate::render::terrain_geoset_gpu::{TerrainGeosetGpu, TerrainGeosetGpuError};
use crate::render::terrain_gpu::{TerrainCameraFrame, TerrainGpu, TerrainGpuError};
use crate::render::terrain_overlay::{OverlayBlockGpuSet, TerrainOverlayGpu};
use crate::render::terrain_shadow_projection::ShadowProjectionGpu;
use crate::render::terrain_textured::TerrainTexturedGpu;
use crate::render::terrain_water_gpu::TerrainWaterGpu;

mod encode;

/// 组合层身份（格式失配错误的层定位；HUD 管线为本层持有不变式，不出
/// 现于失配错误）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameLayer {
    Terrain,
    Model,
    Hud,
}

/// GPU 提交前结构化失败面（每变体锚定违反的不变量；全部 CPU 前置检）。
#[derive(Debug, Clone, PartialEq)]
pub enum Frame3dError {
    /// 帧目标视图格式≠组合器帧格式。
    TargetFormatMismatch {
        target: wgpu::TextureFormat,
        frame: wgpu::TextureFormat,
    },
    /// 层管线格式≠组合器帧格式（HUD 管线为本层持有，恒一致不报）。
    LayerFormatMismatch {
        layer: FrameLayer,
        pipeline: wgpu::TextureFormat,
        frame: wgpu::TextureFormat,
    },
    /// 帧契约要求模型层而渲染器缺席（`ModelSlot::RequiredMissing`——
    /// 装载失败上抛面）。
    ModelMissing,
    /// 挂接但零部件/零索引（无绘制内容；「空模型失败面」）。
    ModelEmpty { vertices: usize, indices: usize },
    /// 部件纹理槽越界载荷表（缺纹理；不静默白贴图回退）。
    ModelTextureMissing { part: usize, slot: usize },
    /// HUD 纹理缺席（quad 纹理下标越界纹理表——gpu_ui 绑定面
    /// `FrameRenderError::TextureMissing` 同款检前置复演，帧级自持承载
    /// 〔frameui 域错误类型无 PartialEq/Display，本层不携它〕）。
    HudTextureMissing { index: u32 },
    /// HUD 层编码期兜底（前置检后绑定面不可达；出现=实现缺陷面——
    /// 静态标签可断言）。
    HudInternal(&'static str),
    /// 地形层 draw 面传播位（空地形拒绝在 `TerrainGpu::new` 上游门）。
    Terrain(TerrainGpuError),
    /// 纹理化地形层 draw 面传播位（绘制范围恒 0..index_count 内——
    /// 本层调用形不可达；保留结构化承载面）。
    TerrainTextured(crate::render::terrain_textured::TerrainTexturedGpuError),
    /// 地形层为相机管线（`new_with_camera`）而帧未带相机——相机变体
    /// 每帧必须有相机输入（P2 线D D1；结构化拒，不沿用上一帧）。
    TerrainCameraRequired,
    /// 地形层为 NDC 管线而帧带相机——NDC 变体无相机 uniform
    /// （相机帧须 `new_with_camera` 建）。
    TerrainCameraUnsupported,
    /// 纹理化地形层带帧相机——纹理化管线为 NDC 验证面，无相机 uniform
    /// （E-0252 纹理面逐 tile UV=R-G1 沿留；相机承载=诊断相机变体
    /// `TerrainGpu::new_with_camera`）。
    TerrainTexturedCameraUnsupported,
    /// 覆盖层带帧相机——覆盖层为 NDC 验证面（E-0298 装载态字节源子格
    /// 域画布），无相机 uniform；相机承载=诊断相机变体，不混装。
    TerrainOverlayCameraUnsupported,
    /// 地面游程带（Terrain geoset）draw 面传播位（纹理引用/纯色未决/范围
    /// 越界——`TerrainGeosetGpu` 结构化错误面）。
    TerrainGeoset(TerrainGeosetGpuError),
    /// 地面游程带带帧相机——该层顶点=世界坐标，变换矩阵由层自身
    /// `write_view_proj`（显式列主序 clip 矩阵）承载，不走 `TerrainCameraFrame`
    /// （格点→世界标度形）；带帧相机即结构化拒（两矩阵承载面不混装）。
    TerrainGeosetCameraUnsupported,
    /// 叠层 GPU pass 缺纹理（槽引用纹理键不在 `SplatGpuInputs::textures` 中——不白垫）。
    SplatTextureMissing {
        layer: u8,
        slot: usize,
        texture: TextureKey,
    },
}

impl std::fmt::Display for Frame3dError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TargetFormatMismatch { target, frame } => {
                write!(f, "帧目标格式失配：目标 {target:?}≠帧 {frame:?}")
            }
            Self::LayerFormatMismatch {
                layer,
                pipeline,
                frame,
            } => {
                write!(f, "层格式失配：{layer:?} 管线 {pipeline:?}≠帧 {frame:?}")
            }
            Self::ModelMissing => write!(f, "帧契约要求模型层而渲染器缺席"),
            Self::ModelEmpty { vertices, indices } => {
                write!(f, "空模型 vertices={vertices} indices={indices}")
            }
            Self::ModelTextureMissing { part, slot } => {
                write!(f, "部件 {part} 纹理槽 {slot} 越界载荷表（缺纹理）")
            }
            Self::HudTextureMissing { index } => {
                write!(f, "HUD 纹理下标 {index} 越界纹理表（缺纹理）")
            }
            Self::HudInternal(why) => write!(f, "HUD 层编码期兜底：{why}"),
            Self::Terrain(e) => write!(f, "地形层失败：{e}"),
            Self::TerrainTextured(e) => write!(f, "纹理化地形层失败：{e}"),
            Self::TerrainCameraRequired => {
                write!(f, "地形相机管线缺帧相机（TerrainCameraFrame 必带）")
            }
            Self::TerrainCameraUnsupported => {
                write!(f, "NDC 地形管线不收相机帧（须 new_with_camera）")
            }
            Self::TerrainTexturedCameraUnsupported => {
                write!(f, "纹理化地形管线不收相机帧（NDC 验证面，无相机 uniform）")
            }
            Self::TerrainOverlayCameraUnsupported => {
                write!(f, "覆盖层管线不收相机帧（NDC 验证面，无相机 uniform）")
            }
            Self::TerrainGeoset(e) => write!(f, "地面游程带失败：{e}"),
            Self::TerrainGeosetCameraUnsupported => {
                write!(f, "地面游程带不收帧相机（矩阵经 write_view_proj 承载）")
            }
            Self::SplatTextureMissing {
                layer,
                slot,
                texture,
            } => write!(f, "叠层 GPU pass 层 {layer} 槽 {slot} 缺纹理 {texture:?}"),
        }
    }
}

impl std::error::Error for Frame3dError {}

/// 模型层槽（帧契约三态——缺模型的显式结构化承载）。
pub enum ModelSlot<'a> {
    /// 本帧无模型层（如对局 HUD-only 帧）——合法缺席，`FrameOutcome::
    /// model_drawn=false`。
    Absent,
    /// 模型层在场（挂接渲染器；格式/几何/纹理校验失败=结构化失败）。
    Attached(&'a mut Model3dRenderer),
    /// 帧契约要求模型层而渲染器缺席（模型装载失败上抛面）→
    /// `Frame3dError::ModelMissing`。
    RequiredMissing,
}

/// 地形层槽（帧契约——诊断/纹理化两管线变体的显式承载；一帧至多一层）。
pub enum TerrainLayer<'a> {
    /// 本帧无地形层（清屏 pass 仍开——E-0216④ clear 同形）。
    None,
    /// 诊断管线（[`TerrainGpu`]：NDC 编码变体或显式矩阵相机变体——
    /// E-0212 刀15/E-0254 消费）。
    Diagnostic(&'a TerrainGpu),
    /// 纹理化管线（[`TerrainTexturedGpu`]；E-0252 纹理面消费——NDC
    /// 验证面编码，无相机 uniform；逐 tile UV=R-G1 沿留）。
    Textured(&'a TerrainTexturedGpu),
    /// 覆盖层（[`TerrainOverlayGpu`]；E-0298 消费——wpm 装载字节源
    /// 子格域纯色显示面；NDC 验证面编码无相机 uniform，「原版路径
    /// 显示外观」声明前置=两网格桥接+类实参沿留）。
    Overlay(&'a TerrainOverlayGpu),
    /// E-0299 逐块覆盖层的 NDC 合帧入口。使用调用方经
    /// [`OverlayBlockGpuSet::advance_frame`] 提交的块序。
    OverlayBlocks(&'a OverlayBlockGpuSet<'a>),
    /// 地面 tile 纹理游程带（[`TerrainGeosetGpu`]；E-0300 L7 消费）＋可选
    /// 纯色覆盖层叠于其上——E-0268 面②`FUN_6f736980` 四段序（①`FUN_6f7376e0`
    /// 地面游程带→②cliff→③`FUN_6f7374a0` 覆盖层）的 ①→③ 同 pass 序。
    /// 层内矩阵=`write_view_proj`（顶点=世界坐标），帧相机必须 None；未闭合
    /// 输入（角记录域/tile 表/特殊格谓词/UV 参数/混合档）=层构造期显式给定
    /// （E-0300 消费契约；cliff/水面/层环三带=结构化 Unsupported 不在此槽）。
    Geoset {
        /// 地面游程带。
        ground: &'a TerrainGeosetGpu,
        /// 叠加的纯色覆盖层（None=仅地面游程带）。
        overlay: Option<&'a TerrainOverlayGpu>,
        /// E-0300 的投影掩码，按 E-0268 层 2 提交。
        projection: Option<&'a ShadowProjectionGpu>,
        /// E-0300 水体通道。挂接投影时按 E-0268 层 14 提交。
        water: Option<&'a TerrainWaterGpu>,
    },
}

/// 世界模型实例一条绘制（渲染器下标+世界矩阵；2026-11-18 场景实体
/// 驱动链刀——矩阵=放置变换 [`crate::render::entity_binding::ModelTransform::
/// matrix`] 列主序形）。
#[derive(Debug, Clone, Copy)]
pub struct WorldModelDraw {
    /// 渲染器下标（= [`WorldModels::renderers`] 下标）。
    pub renderer: usize,
    /// 世界矩阵（列主序 4×4）。
    pub world: crate::render::model3d::Mat4,
}

/// 逐实例姿态引用（E-0332 消费注记二；2026-12-05 UANIM-2）：`buffer`＝该实例本帧的姿态
/// 顶点缓冲（与渲染器顶点缓冲同形——[`crate::render::model3d::Model3dRenderer::pose_vertex_bytes`]
/// 产物）；`renderer`＝所属渲染器下标（与绘制清单该项不符的姿态引用被忽略）。
#[derive(Clone)]
pub struct PoseRef {
    pub renderer: usize,
    pub buffer: wgpu::Buffer,
}

/// Geometry source for one entry in the windowed world's draw list.
#[derive(Clone)]
pub enum WindowedPose {
    Shared,
    Uploaded(PoseRef),
    Clipped,
}

/// 世界模型层（多渲染器×多实例单 pass 组合面——实例间深度交互由
/// 单 pass 保障；渲染器=唯一模型，实例=实体放置）。
pub struct WorldModels<'a> {
    /// 唯一模型渲染器集（每唯一已解析路径一个）。
    pub renderers: &'a mut [crate::render::model3d::Model3dRenderer],
    /// 绘制清单（渲染器下标×世界矩阵）。
    pub draws: &'a [WorldModelDraw],
    /// 视图投影（调用方合成——场景相机承载声明归调用方）。
    pub view_proj: crate::render::model3d::Mat4,
    /// 动画时刻（Some=每渲染器 `render_animated(t)` 一次；None=静态）。
    pub anim_ms: Option<f32>,
    /// 每实体 PRE2 宿主（E-0326 增补二 消费；None=层不承载粒子——零退化）。
    /// 同 pass 在模型几何之后发射（C4：共享深度缓冲、按 `priority_plane` 序）。
    pub particles: Option<&'a mut crate::render::particle2_host::WorldParticleHosts>,
}

impl WorldModels<'_> {
    /// 对世界模型层全部渲染器施加全局粒子密度档（E-0326 未决② 消费：对局
    /// 单位模型 PRE2 渲染路径）。
    ///
    /// 仅当渲染器已挂载 PRE2 时生效；未挂载=不动（缺省 `density_scale=1.0f`
    /// 保持，零破坏既有像素回归）。返回施加密度的渲染器数。**严禁对 RIBB
    /// 施加密度缩放**（`WorldModels` 不涉 ribbon 渲染器）。
    pub fn apply_particles_pref(&mut self, pref_val: i32) -> usize {
        let mut count = 0;
        for r in self.renderers.iter_mut() {
            if r.apply_particles_pref(pref_val).is_some() {
                count += 1;
            }
        }
        count
    }
}

/// 一帧的层输入（借用面：GPU 资源归调用方持有，本层只组合）。
pub struct RenderFrame<'a> {
    /// 地形层（三态契约见 [`TerrainLayer`]）。
    pub terrain: TerrainLayer<'a>,
    /// 模型层（三态契约见 [`ModelSlot`]）。
    pub model: ModelSlot<'a>,
    /// 世界模型层（实体驱动多实例；None=缺席〔与单模型槽互不排斥——
    /// 绘制序 world_models→model〕）。
    pub world_models: Option<WorldModels<'a>>,
    /// 动画时刻（序列毫秒域；Some=绘制前 `render_animated(t)`——时间值
    /// 由调用方供给，本层不持钟不推进；None=跳过〔静态/调用方自理〕）。
    pub model_anim_ms: Option<f32>,
    /// HUD 层（空 DrawList 合法=清屏帧）。
    pub hud: &'a DrawList,
    /// HUD 纹理表（与 `hud.textures` 下标对应，经
    /// `crate::render::quad::upload_rgba8_mips` 上传的跨帧持久纹理）。
    pub hud_textures: &'a [wgpu::Texture],
    /// 地形相机帧（P2 线D D1·E-0254 消费：地形层为诊断相机管线
    /// （`TerrainGpu::new_with_camera`）时必带；诊断 NDC 管线与纹理化
    /// 管线=必须 None——三态由 [`Frame3dError::TerrainCameraRequired`]/
    /// [`Frame3dError::TerrainCameraUnsupported`]/
    /// [`Frame3dError::TerrainTexturedCameraUnsupported`] 结构化守门）。
    pub camera: Option<&'a TerrainCameraFrame>,
    /// 0xa0 叠层带（E-0268 增补 A/B 消费·SPLAT-W2；`None`＝层缺席——
    /// 走查器在帧前更新（调用方侧），本层只读出站发射清单；产品入口无
    /// 叠层池＝显式缺席，不造缺省）。
    pub splats: Option<SplatFrame<'a>>,
}

impl<'a> RenderFrame<'a> {
    /// HUD-only 帧（无地形无模型）。
    pub fn hud_only(hud: &'a DrawList, hud_textures: &'a [wgpu::Texture]) -> Self {
        Self {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud,
            hud_textures,
            camera: None,
            splats: None,
        }
    }
}

/// 一帧组合结果（层在场性观察面——测试/日志用）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameOutcome {
    pub terrain_drawn: bool,
    pub model_drawn: bool,
    pub hud_quads: usize,
    /// 地形层为纹理化管线（诊断/纹理化两变体在场性判别面）。
    pub terrain_textured: bool,
    /// 实际请求的动画时刻（Attached+Some 时记请求值；蒙皮是否发生另由
    /// `Model3dRenderer::has_skeleton` 决定——本层不重复判定）。
    pub anim_applied: Option<f32>,
    /// 世界模型层实例绘制数（0=层缺席/空清单；2026-11-18 场景实体驱动
    /// 链刀——实体驱动呈现观察面）。
    pub world_model_instances: u32,
    /// Encoded indexed draws for the world model pass and distance material bands.
    pub world_material_draws: [usize; 2],
    /// 世界模型层 PRE2 粒子批数（E-0326 增补二 消费；0=未挂载/未步进/零记录
    /// ——生产推进未接线（dt 沿留⑥）时恒 0，显式步进后>0）。
    pub world_particle_batches: usize,
    /// 0xa0 叠层带站发射清单（E-0268 增补 B 站序；`(站, 槽清单)` 按发射序——
    /// 含空站＝站运行零槽绘，门关站整站缺席；层缺席＝空表。SPLAT-W2 观察面，
    /// 无 GPU 栅格化管线＝带不入呈现）。
    pub splat_stations: Vec<(SplatStation, Vec<usize>)>,
    /// 0xa0 叠层提交记录（SPLAT-W3 层 7＋SPLAT-W4 其余六站＝全七站 19/3/8/17/4/7/21）——
    /// 按站发射序×槽下标升序给出逐槽顶点/索引计数、色带选择、纹理身份与已核证设备态；
    /// 与 `splat_stations` 同源同门。层缺席/全站空＝空表。
    pub splat_draws: Vec<SplatDrawSummary>,
    /// 跳过记录的站槽（active／类号表／纹理／几何四道前置检失败或站 21 单槽空/越界；
    /// 不静默造空提交）。
    pub splat_skips: Vec<SplatDrawSkip>,
    /// 叠层 GPU 栅格化 pass 实际发射的 draw 数量（SPLAT-W5 解锁：`splats=None` 或
    /// `splats.gpu=None` 时恒为 0）。
    pub splat_gpu_draws: usize,
}

/// 一次性深度视图（Depth24Plus RENDER_ATTACHMENT；模块内 oracle 直绘面
/// 与 pass 附着共用格式）。
pub(crate) fn one_shot_depth_view(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("war3-depth-oneshot"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

/// RenderFrame 组合器（持有 HUD 直绘器+深度纹理缓存+惰性叠层 GPU 栅格化器；跨帧复用，目标
/// 尺寸变化时深度纹理重建——深度格式 Depth24Plus 与颜色格式无关）。
pub struct Frame3d {
    format: wgpu::TextureFormat,
    ui: GpuUiRenderer,
    depth: Option<(u32, u32, wgpu::TextureView)>,
    splat_pass: Option<SplatGpuPass>,
    world_viewport: Option<[f32; 4]>,
}

impl Frame3d {
    /// 按帧格式创建（离屏验证面 `Rgba8Unorm`；surface 集成时=surface
    /// 格式，经 [`Self::ensure_format`] 原地换）。
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self {
            format,
            ui: GpuUiRenderer::new(device, queue, format),
            depth: None,
            splat_pass: None,
            world_viewport: None,
        }
    }

    /// 世界层归一化矩形 [左, 下, 右, 上]（各边 0..1），随目标尺寸重新像素化。
    /// None 保持全屏。全帧清屏、独立模型与 HUD 不受影响。
    pub fn set_world_viewport(&mut self, rect: Option<[f32; 4]>) {
        self.world_viewport = rect;
    }

    /// 帧格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 帧格式变化时原地换（surface 重配后调用；HUD 直绘器管线与叠层 pass 同步换格式，
    /// 深度纹理缓存保留——深度格式与颜色无关）。
    pub fn ensure_format(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) {
        if self.format == format {
            return;
        }
        self.ui.ensure_format(device, queue, format);
        if let Some(sp) = self.splat_pass.as_mut() {
            sp.ensure_format(format);
        }
        self.format = format;
    }

    /// HUD 纹理 epoch 透传（[`GpuUiRenderer::set_texture_epoch`] 同契约：
    /// 换值即清跨帧 bind 缓存；纹理表变化须先换 epoch）。
    pub fn set_hud_texture_epoch(&mut self, epoch: u64) {
        self.ui.set_texture_epoch(epoch);
    }

    /// 深度纹理确保（模型 pass 附着面；按目标尺寸缓存重建）。
    fn ensure_depth(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> &wgpu::TextureView {
        let stale = !matches!(&self.depth, Some((w, h, _)) if *w == width && *h == height);
        if stale {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("war3-frame3d-depth"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth24Plus,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            self.depth = Some((width, height, view));
        }
        self.depth
            .as_ref()
            .map(|(_, _, v)| v)
            .expect("深度缓存已在位")
    }
}
