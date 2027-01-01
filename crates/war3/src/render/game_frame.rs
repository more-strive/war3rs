//! 对局帧装配面：真实地图首帧的**地形层+已证模型层** CPU 装配与 GPU
//! 就绪件（2026-11-16 渲染链窗；消费既有证据，零新取证零新 E-ID）。
//!
//! 证据链（全部既有 E-ID）：
//! - **E-0212 刀15**（[`crate::mapload::parse_w3e_terrain`] 引擎读体+w3e
//!   字段面）×[`TerrainRenderData`]（结构层校验）×[`build_terrain_mesh`]
//!   （确定性网格生成，`TileLayout` 调用方声明——映射证据未闭合）——
//!   [`TerrainFace`] 只串既有产品面，不新增字段语义。
//! - **E-0235 刀1..12**（[`crate::model::parse`] 22 分节解析核）×刀2/3
//!   （[`ModelMesh`] GEOS 合批+材质配对三源定谳+纹理槽）×刀10·⑤班
//!   （[`Skeleton`]+逐顶点骨下标=CPU 蒙皮输入）——[`ModelFace`] 只装配。
//! - **E-0235 语料锚二**：HeroArchMage.mdx（war3.mpq，182613B，sha256
//!   `693d6a43…`，tests/model_mdlx_e0235 在案）=[`PROVEN_MODEL_MPQ_PATH`]
//!   缺省已证模型。**实体→模型路径解析源=U-ER-1 未证**——首帧模型是显式
//!   声明的已证语料档，**不是真实对局实体驱动**（实体级绑定/渲染归
//!   `entity_render`+后续刀；合成承载不冒充对局内容）。
//! - **E-0235 刀2/3 承载声明继承**：静态绑定姿态直绘/相机=CAMS[0]（无
//!   相机模型=menu_preview 同形回退承载，工程声明非原版语义）/纹理缺档=
//!   该路径软记录+1×1 白垫（索引对齐=灰回退）；光照/材质混合/动画语义
//!   逐域未证=Pending 不实现。
//! - **E-0212 刀15×E-0235×E-0216①④**：GPU 就绪件 [`SceneGpu`] = 既有
//!   [`TerrainGpu`]（诊断管线——**诊断编码色=验证面编码，不是原版地形
//!   外观**；地形纹理链=Pending）+ [`Model3dRenderer::with_skeleton`]
//!   既有构造面；组合序归 [`super::frame3d`]（Terrain→Model→HUD 固定序）。
//!
//! 失败面（结构化，不静默）：地形=开档/读取/解析/结构层/网格五阶段
//! （[`TerrainFaceError`]）；模型=读取/解析两阶段（[`ModelFaceError`]，
//! 纹理缺席是软记录非失败——刀3 承载）。调用方自行决定降级（HUD-only
//! 帧契约合法）或上抛。

use std::io;
use std::path::Path;

use crate::mapload::{parse_w3e_terrain, MapArchive, MapFmtError};
use crate::model::{parse as parse_mdlx, MdlxError, MdlxModel};
use crate::render::anima::Skeleton;
use crate::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use crate::render::terrain::{engine_rec3_flags, TerrainDataError, TerrainRenderData};
use crate::render::terrain_art::TerrainTextureAssembly;
use crate::render::terrain_fog_mask::MapShadowPixels;
use crate::render::terrain_gpu::TerrainGpu;
use crate::render::terrain_mesh::{build_terrain_mesh, TerrainMesh, TerrainMeshError, TileLayout};
use crate::render::wgpu;

/// 首帧缺省已证模型（E-0235 语料锚二；war3.mpq 档内路径，原样大小写）。
///
/// 资源身份：182613 B，sha256 `693d6a438cbe7620227e4bf1fb4b772cb956038d72e
/// fadeb025593f2b530baea`（tests/model_mdlx_e0235 真档对拍锚）。**这是显式
/// 声明的已证语料档，非实体→模型解析产物**（U-ER-1 未证沿留）。
pub const PROVEN_MODEL_MPQ_PATH: &str = "Units\\Human\\HeroArchMage\\HeroArchMage.mdx";

/// 纹理垫（1×1 白，RGBA8）——TEXS 路径读档/解码失败时的索引对齐垫件
/// （menu_preview 同形；`texture_slot`=`texture_paths` 下标，跳推会错位）。
fn white_pad_payload() -> TexturePayload {
    TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![255, 255, 255, 255],
    }
}

/// TEXS 占位键补全（CAM-TILEWH2 契约纯函数）：`replaceable` 匹配 `repl` 键且
/// `path` 空的项补路径并置 `replaceable=0`（后续 mesh/装载按常规路径登记）；
/// 匹配外项零改动。纯装载域等价承载声明（引擎=运行期注册施写）。
fn complete_replaceables(model: &mut crate::model::MdlxModel, repl: &[(u32, String)]) {
    if repl.is_empty() {
        return;
    }
    for tex in &mut model.textures {
        if tex.path.is_empty() {
            if let Some((_, path)) = repl.iter().find(|(k, _)| *k == tex.replaceable) {
                tex.path = path.clone();
                tex.replaceable = 0;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 地形层（真实地图 w3e → 网格）
// ---------------------------------------------------------------------------

/// 地形层装配失败（五阶段结构化；不静默）。
#[derive(Debug)]
pub enum TerrainFaceError {
    /// 地图容器开档失败（[`MapArchive::open`]）。
    Open(io::Error),
    /// war3map.w3e 档内读取失败。
    Read(io::Error),
    /// w3e 解析失败（引擎读体错误面）。
    Parse(MapFmtError),
    /// 结构层校验失败（版本门/尺寸等式/全消费）。
    Data(TerrainDataError),
    /// 网格生成失败（v<11 拒绝/空格网）。
    Mesh(TerrainMeshError),
}

impl std::fmt::Display for TerrainFaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Open(e) => write!(f, "地图容器开档失败：{e}"),
            Self::Read(e) => write!(f, "war3map.w3e 读取失败：{e}"),
            Self::Parse(e) => write!(f, "w3e 解析失败：{e}"),
            Self::Data(e) => write!(f, "结构层校验失败：{e}"),
            Self::Mesh(e) => write!(f, "网格生成失败：{e}"),
        }
    }
}

impl std::error::Error for TerrainFaceError {}

/// 地形层 CPU 装配（真实地图 w3e → 引擎读体 → 结构层 → 网格）。
///
/// 确定性：同输入同输出（三段均为纯函数链，无哈希容器无时钟）。
pub struct TerrainFace {
    /// 结构层产物（tileset/引用 id/tail 等证据字段保留——网格不消费的域
    /// 不丢，登记/后续纹理链刀消费）。
    pub data: TerrainRenderData,
    /// 确定性网格（`layout` 原样携带——消费方声明域）。
    pub mesh: TerrainMesh,
    /// 地图装载阶段的全局阴影网格（E-0298）。
    pub shadow_pixels: MapShadowPixels,
}

impl TerrainFace {
    /// 从地图容器文件装配（`layout` 调用方声明——映射证据未闭合，
    /// 语料面验收录 `RowMajor`〔render_terrain_gpu_e0212 同口径〕）。
    pub fn from_map_file(map_path: &Path, layout: TileLayout) -> Result<Self, TerrainFaceError> {
        let mut archive = MapArchive::open(map_path).map_err(TerrainFaceError::Open)?;
        let raw = archive
            .read(b"war3map.w3e")
            .map_err(TerrainFaceError::Read)?;
        let parsed = parse_w3e_terrain(&raw).map_err(TerrainFaceError::Parse)?;
        let data =
            TerrainRenderData::from_w3e(&parsed, raw.len()).map_err(TerrainFaceError::Data)?;
        let mesh = build_terrain_mesh(&data, layout).map_err(TerrainFaceError::Mesh)?;
        let shd = archive.read(b"war3map.shd").ok();
        let shadow_pixels = MapShadowPixels::from_shd(data.width, data.height, shd.as_deref(), |i| {
            engine_rec3_flags(&data.tiles[i])
        });
        Ok(TerrainFace { data, mesh, shadow_pixels })
    }
}

/// 真档地形资源装配（w3e 结构 + tileset→地块纹理逐槽结果）。
///
/// 资源读取闭包由调用方按原版覆盖序注入（`AssetFlow::read_asset` 等）；
/// 纹理失败不是硬失败——错误逐槽留在 [`TerrainTextureAssembly`]，供上层
/// 决定上报/降级，绝不静默跳过槽或白垫冒充。
pub struct TerrainAssetFace {
    /// w3e → 结构层 → 网格（既有 [`TerrainFace`]，零字段重实现）。
    pub terrain: TerrainFace,
    /// tileset id 表序对应的逐槽纹理装配结果。
    pub textures: TerrainTextureAssembly,
}

impl TerrainAssetFace {
    /// 从地图容器 + 资源读取闭包装配（Booty Bay 真档验收入口）。
    pub fn from_map_file(
        map_path: &Path,
        layout: TileLayout,
        read: &mut impl FnMut(&str) -> io::Result<Vec<u8>>,
    ) -> Result<Self, TerrainFaceError> {
        let terrain = TerrainFace::from_map_file(map_path, layout)?;
        let textures = TerrainTextureAssembly::from_reader(&terrain.data, read);
        Ok(Self { terrain, textures })
    }
}

// ---------------------------------------------------------------------------
// 模型层（已证模型 → 网格/骨架/纹理/相机）
// ---------------------------------------------------------------------------

/// 模型层装配失败（两阶段硬面；纹理缺席是软记录非失败——刀3 承载）。
#[derive(Debug)]
pub enum ModelFaceError {
    /// 模型字节读取失败（档内路径 miss/读流失败）。
    Read(io::Error),
    /// MDLX 解析失败（22 分节错误面）。
    Parse(MdlxError),
    /// GNDX→MTGC/MATS 组链解析失败（组链消费刀新增；语料零命中=档损面）。
    SkinGroups(crate::render::anima::VertexNodeMapError),
}

impl std::fmt::Display for ModelFaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(e) => write!(f, "模型读取失败：{e}"),
            Self::Parse(e) => write!(f, "MDLX 解析失败：{e}"),
            Self::SkinGroups(e) => write!(f, "蒙皮组链解析失败：{e:?}"),
        }
    }
}

impl std::error::Error for ModelFaceError {}

/// 模型层 CPU 装配（已证模型 → 网格/骨架/纹理载荷/场景相机）。
///
/// `read` = 档内字节读取闭包（链首中=覆盖序消费由调用方承载——本模块不
/// 持档链；`HudRuntime::read_texture_bytes`/裸 [`crate::mpq::Archive`] 均可
/// 注入）。纹理载荷与 [`ModelMesh::texture_paths`] **下标严格对齐**：
/// 失败路径进 [`ModelFace::tex_failed`] 软记录并以 1×1 白垫占位（灰回退，
/// 刀3 承载），不跳推不错位。
pub struct ModelFace {
    /// 装入的档内路径（原样）。
    pub path: String,
    /// 解析产物（审计面——geosets/SEQS/TEXS 等证据字段可查）。
    pub model: MdlxModel,
    /// 合批网格（条带 CPU 展开+纹理槽）。
    pub mesh: ModelMesh,
    /// 骨架（零节点模型=None——bind pose 承载）。
    pub skeleton: Option<Skeleton>,
    /// 组链解析产物（GNDX→MTGC/MATS 单一源，与 `mesh.vertices` 同序；
    /// E-0260 ②消费：GNDX 直索引+几何集带选通+调色板构建侧表——零节点=
    /// 空表）。
    pub vertex_nodes: crate::render::anima::VertexNodeMap,
    /// 纹理载荷（TEXS 路径序；失败位=白垫）。
    pub textures: Vec<TexturePayload>,
    /// 读档/解码失败路径软记录（与白垫位对齐）。
    pub tex_failed: Vec<String>,
    /// 场景相机（CAMS[0] 证据形；无相机模型=工程回退承载——见下）。
    pub scene: SceneCamera,
    /// 相机来源（`true`=CAMS[0] 证据形；`false`=工程回退承载——menu_preview
    /// 同形值，非原版语义声明）。
    pub camera_from_model: bool,
}

impl ModelFace {
    /// 从读取闭包装配已证模型。
    pub fn from_reader(
        read: impl FnMut(&str) -> io::Result<Vec<u8>>,
        path: &str,
    ) -> Result<Self, ModelFaceError> {
        Self::from_reader_impl(read, path, None, &[], false)
    }

    /// replaceable 键补全形（CAM-TILEWH2 修复契约落码·R289）：`repl`＝
    /// 「replaceable 键→已装载纹理路径」表（调用方按可破坏物档案行
    /// texID/texFile 解析——R288 键 32/34 契约）。解析产物内 TEXS 占位项
    /// （replaceable 匹配键且 path 空）按表补路径并置 replaceable=0＝
    /// **引擎注册施加链（注册表→键匹配写站）的装载域等价承载**（引擎＝
    /// 运行期按键施写，本域＝装载期补全；原值保留面＝沿留）。匹配外的
    /// 解析字节零改动。
    pub fn from_reader_with_replaceables(
        read: impl FnMut(&str) -> io::Result<Vec<u8>>,
        path: &str,
        repl: &[(u32, String)],
    ) -> Result<Self, ModelFaceError> {
        Self::from_reader_impl(read, path, None, repl, false)
    }

    /// 队色输入形（R286 设计消费·R293 落码）：`team`＝`TeamColorMeshInput`
    /// （corpus 色谱按声明下标取对）——replaceable 1/2 部件按队色槽烘焙
    /// （`ModelMesh::build_with_team`）。组合形＝[`Self::from_reader_full`]。
    pub fn from_reader_with_team(
        read: impl FnMut(&str) -> io::Result<Vec<u8>>,
        path: &str,
        team: &crate::render::model3d::TeamColorMeshInput,
    ) -> Result<Self, ModelFaceError> {
        Self::from_reader_impl(read, path, Some(team), &[], false)
    }

    /// 组合形（队色＋replaceable 键补全双输入——世界场景模型单源）。
    pub fn from_reader_full(
        read: impl FnMut(&str) -> io::Result<Vec<u8>>,
        path: &str,
        team: Option<&crate::render::model3d::TeamColorMeshInput>,
        repl: &[(u32, String)],
    ) -> Result<Self, ModelFaceError> {
        Self::from_reader_impl(read, path, team, repl, false)
    }

    pub(super) fn from_world_reader(
        read: impl FnMut(&str) -> io::Result<Vec<u8>>,
        path: &str,
        team: Option<&crate::render::model3d::TeamColorMeshInput>,
        repl: &[(u32, String)],
    ) -> Result<Self, ModelFaceError> {
        Self::from_reader_impl(read, path, team, repl, true)
    }

    fn from_reader_impl(
        mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
        path: &str,
        team: Option<&crate::render::model3d::TeamColorMeshInput>,
        repl: &[(u32, String)],
        world: bool,
    ) -> Result<Self, ModelFaceError> {
        let bytes = read(path).map_err(ModelFaceError::Read)?;
        let mut model = parse_mdlx(&bytes).map_err(ModelFaceError::Parse)?;
        complete_replaceables(&mut model, repl);
        let mesh = match (world, team) {
            (true, team) => ModelMesh::build_world(&model, team),
            (false, Some(t)) => ModelMesh::build_with_team(&model, t),
            (false, None) => ModelMesh::build(&model),
        };
        // 纹理载荷（下标对齐；失败=软记录+白垫）。
        let mut textures = Vec::with_capacity(mesh.texture_paths.len());
        let mut tex_failed = Vec::new();
        for tex_path in &mesh.texture_paths {
            let payload = read(tex_path).ok().and_then(|raw| {
                if tex_path
                    .rsplit_once('.')
                    .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("tga"))
                {
                    let image = crate::tga::decode(&raw).ok()?;
                    return Some(TexturePayload {
                        width: u32::from(image.width),
                        height: u32::from(image.height),
                        rgba: crate::render::texture::bgra_to_rgba(&image.bgra),
                    });
                }
                let surface = crate::assetflow::decode_blp_bytes(&raw, 0).ok()?;
                let rgba = crate::render::texture::rgba8_payload(&surface.pixels, 0).ok()?;
                Some(TexturePayload {
                    width: surface.width,
                    height: surface.height,
                    rgba,
                })
            });
            match payload {
                Some(payload) => textures.push(payload),
                None => {
                    tex_failed.push(tex_path.clone());
                    textures.push(white_pad_payload());
                }
            }
        }
        // 骨架+组链解析（单一源——entity_render `EntityRenderRegistry::
        // bind`/menu_preview 同源；空 geoset 跳过；全产物=0x30 调色板输入
        // 视图+带下标审计视图）。
        let skeleton = if world {
            Skeleton::build_world(&model)
        } else {
            Skeleton::build(&model)
        };
        let vertex_nodes = mesh
            .resolve_vertex_nodes(&model, &skeleton)
            .map_err(ModelFaceError::SkinGroups)?;
        // 场景相机：CAMS[0] 证据形；无相机=menu_preview 同形工程回退承载。
        let (scene, camera_from_model) = match model.cameras.first() {
            Some(c) => (SceneCamera::from_first(c), true),
            None => (
                SceneCamera {
                    eye: [0.0, -1000.0, 400.0],
                    at: [0.0, 0.0, 0.0],
                    fov: 0.54,
                    near: 1.0,
                    far: 35000.0,
                },
                false,
            ),
        };
        Ok(ModelFace {
            path: path.to_string(),
            model,
            mesh,
            skeleton: (skeleton.node_count() > 0).then_some(skeleton),
            vertex_nodes,
            textures,
            tex_failed,
            scene,
            camera_from_model,
        })
    }

    /// 骨架在场=快照走蒙皮路径（与 [`Skeleton::node_count`] 判定同源）。
    pub fn animated(&self) -> bool {
        self.skeleton
            .as_ref()
            .is_some_and(|s| s.node_count() > 0 && !self.vertex_nodes.node_of_vertex.is_empty())
    }
}

// ---------------------------------------------------------------------------
// GPU 就绪件（格式绑定；surface 格式变化→重建）
// ---------------------------------------------------------------------------

/// 场景 GPU 就绪件（地形管线+模型渲染器；一个实例服务一对 CPU 面，格式
/// 固定——surface 重配换格式后须重建，[`super::frame3d`] 前置检会拒失配）。
pub struct SceneGpu {
    /// 地形层（诊断管线——验证面编码，非原版地形外观）。
    pub terrain: TerrainGpu,
    /// 模型层（静态绑定姿态/骨架蒙皮两用）。
    pub model: Model3dRenderer,
}

impl SceneGpu {
    /// 按帧格式构建（`Rgba8Unorm`=离屏验证面；surface 集成=surface 格式）。
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        terrain: &TerrainFace,
        model: &ModelFace,
    ) -> Self {
        let terrain_gpu = TerrainGpu::new(device, queue, &terrain.mesh, format)
            .expect("SceneGpu：地形管线构建（mesh 已过结构层+网格双校验）");
        let model_renderer = Model3dRenderer::with_skeleton(
            device,
            queue,
            format,
            &model.mesh,
            &model.scene,
            &model.textures,
            model.skeleton.clone(),
            model.vertex_nodes.clone(),
        );
        SceneGpu {
            terrain: terrain_gpu,
            model: model_renderer,
        }
    }
}
