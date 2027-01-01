//! 模型 3D 渲染（E-0235 刀2 几何首点灯+刀3 纹理化）。
//!
//! **工程承载声明（未证处不实现——沿留登记）**：
//! - 静态绑定姿态：GEOS 顶点=绑定空间原值直绘（蒙皮站 FUN_6f0f1370 已证
//!   =骨矩阵 CPU 变换，动画/骨骼链消费=后续刀）。
//! - 相机=CAMS[0]（E-0189 契约=模型相机节点）。三浮点语义已证（E-0295
//!   事实⑱⑳+E-0297⑱+运行期注记三）：fov/far/near=文件域零换算——
//!   near 取文件域（`_exp`=331），旧 near=100「引擎侧常量」=误读 +0x8c
//!   （轨 id1 ctor 缺省），2026-11-25 退役；投影 z 行须经
//!   [`ndc_z_unit_range`] 适配 wgpu 裁剪体。
//! - **几何集可见度（2026-11-25 消费）**：GEOA alpha 经 E-0235 ㉗量化成
//!   帧字节，字节 0 的部件不进绘制集（E-0274 ③④）——求值按序列分帧
//!   （E-0276 ②）、活动序列：角层＝请求队列头（E-0306 增补节 M9 消费刀）、
//!   背景与其余路径＝SEQS[0]（E-0302，经裁定范围收窄——`set_active_sequence`），
//!   见 [`crate::render::geoset_anim`]。菜单片元 alpha 另按 E-0303 契约 7 调制。
//! - **图元分段（2026-11-19 消费升级）**：GEOS→设备图元=E-0285 定谳链
//!   （PTYP→mode 跳转表 FUN_6f13c200+模合并段写方 FUN_6f13b940——经
//!   [`crate::render::drawpass::geoset_segments`] 单一源；**勘正旧「PTYP=4
//!   条带滑窗展开」工程承载**：PTYP4→mode3→GL_TRIANGLES=每三索引一三角，
//!   旧展开多产 3(n−2) 索引非原版契约）。三角形族设备图元（TRIANGLES/
//!   STRIP/FAN）按 GL 语义展开进 TriangleList 索引流（STRIP 奇数三角绕序
//!   翻转=GL 规范分解）。POINTS/LINES/LINE_STRIP 无三角形等价发射——计数跳过
//!   （结构化承载 [`ModelMesh::line_prim_segments`]，语料三角形族不触）。
//! - **刀3 纹理化**：配对=geoset.material_index()→材质→层0 textureId→
//!   TEXS 路径（三源定谳：消费体 FUN_6f749c10〔`geoset[+0x90]×0xa4+材质
//!   数组`+层 `+8` 域×0x10c TEXS 域+replaceable 分流〕+双档语料越界零
//!   反例）。着色=E-0274 事实③调制公式**菜单缺省恒等承载**（基色/标量/
//!   帧字节写方=求值/安装域未证沿留——同「趟色 A≈1.0」缺省口径；旧
//!   「纹理色×深度 ramp」零证据占位 2026-11-20 消费刀退役——屏幕级像素
//!   对拍定谳其为菜单整体偏暗/贴图平色主根因）；replaceable 贴图＝队色域
//!   （e0279 增补（SPLAT-EV）B 节 TEAMCOLOR-W 消费，2026-12-06：replaceable==1/2
//!   且建网格带队色输入〔[`ModelMesh::build_with_team`]〕⇒ 对应队色槽〔匹配键
//!   字节=S10 第 64 行〕；无输入＝灰阶回退维持；其余 replaceable 值灰阶——站点键
//!   0x15/0x16/0x1f/运行期键纹理语义不在证据内）；**UV 集号＝层 `+0x28`
//!   （[`crate::model::MaterialLayer::uv_set_id`]；E-0303 事实㊲，2026-11-28 勘正旧
//!   「层 uvSlot 域〔+0x24〕」读法——+0x24 是纹理动画号，非 UV 集号）：0xffffffff=
//!   无指定→缺省首 UVAS 集〔E-0274 勘误〕；越界引用拒绝+计数如实承载——与
//!   [`crate::render::drawpass::build_menu_pass_table`] 同口径**。
//! - **菜单材质（E-0303 契约 4/7/8）**：LAYS 层0→设备混合档、层 alpha
//!   帧字节和逐部件渲染态。层 alpha 和 KGAO 可见度字节独立调制纹理 alpha，
//!   不写色基 alpha；E-0234 的 alpha 测试取调制后的值。此链只由菜单构造器启用；
//!   对局渲染沿用原承载。
//! - **菜单模型批光照＋雾（E-0304 增补四契约 v4，2026-11-29）**：顶点流
//!   `{pos3,uv2,light4}`——`light`＝逐顶点灯项（引擎灯值域、选灯稳态
//!   `min(上限,候选)`、`att=1/(1+0.0005·d²)`，见 [`crate::render::model_shading`]；
//!   法线 NRMS 经调色板线性臂 CPU 蒙皮）；片元＝灯项×趟色（Unshaded 仅
//!   EMISSION）含 alpha 钳 [0,1]→纹理 MODULATE→雾只混 RGB→alpha 测试/混合。
//!   逐部件旗（记录 bit0 光照／bit1 雾）与雾五字段（`UI\MiscData.txt`
//!   `[MenuZFog]`）由 [`Model3dRenderer::set_scene_shading`] 交入——**只给主菜单
//!   背景渲染器开启**（角层带路径与对局实体路径未证，维持现行承载）。
//! - **菜单背面剔除（E-0303 第 70 轮「CULL 承载契约」，2026-11-30 M4）**：菜单路径
//!   有效态＝基态（LEQUAL＋写深度＋剔除背面）∧ ¬组记录旗（[`menu_effective_state`]）；
//!   引擎不配置绕序（GL 缺省 CCW／BACK），正面判据＝透视相机路
//!   `dot((v1−v0)×(v2−v0), eye−v0)>0`／正交路绕序法向 z＞0；组记录旗式按引擎
//!   `FUN_6f13ca00` 循环尾段（[`MenuMaterial::from_layer`]；深度写关闭位看 shading 位 7）。
//!   对局实体路径不变（不剔除）。
//!
//! 证据：E-0235 事实③⑦+刀3 配对定谳（消费体+双档）+提交站 FUN_6f0f1370；
//! 图元段表=E-0285e（映射表+模合并）×E-0274 事实①（段循环 asm）；E-0304
//! 事实㉓–㉘（光照／雾）；E-0303 第 70 轮增补节（CULL 承载契约／旗式）。

use crate::render::model_shading::{EngineLight, SceneFog, ShadeLight};
use crate::render::wgpu;

pub use camera::{
    bg_camera_mvp_e0295, look_at_d3d_z_up, look_at_z_up, mat_mul, ndc_z_unit_range, ortho_e0233,
    perspective, perspective_e0295, CameraAnimFace, Mat4, SceneCamera, CAMS_CTOR,
    CAMS_CTOR_F32_0X60, CAMS_CTOR_F32_0X64, CAMS_CTOR_TRACK_GSEQ_NONE, CAMS_CTOR_TRACK_LINE_TYPE,
    LAYER_DEFAULT_HOST_RECT_E0295,
};
pub use draw::DrawPhase;
pub use instance_pose::POSE_VERTEX_STRIDE;
pub use mesh::{MeshPart, ModelMesh, TeamColorMeshInput};
pub use pipeline::{
    menu_effective_state, world_effective_state, DepthCompare, MenuMaterial, PartDepthState,
};

use self::pipeline::PartPipeline;

mod animation;
mod camera;
mod draw;
mod instance_pose;
pub(super) mod instance_light;
mod mesh;
mod particles;
mod pipeline;
mod shading;

/// 纹理载荷（尺寸+RGBA8；调用方经 BLP 解码链产出）。
pub struct TexturePayload {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// 纹理化模型渲染器（部件级换绑；灰部件=1×1 白贴图）。
pub struct Model3dRenderer {
    bgl: wgpu::BindGroupLayout,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    /// 按混合档和设备渲染态去重；同档不同深度/剔除态必须分管线。
    pipelines: Vec<(PartPipeline, wgpu::RenderPipeline)>,
    /// 实例化管线（与世界实例路 `instance_uniforms` 作第二顶点流配套；
    /// 逐部件一次 `draw_indexed(0..count)` 取代逐实例动态偏移发射，绘制序与
    /// 逐实例路径逐项一致——同部件内实例 0..count 序）。
    instanced_pipelines: Vec<(PartPipeline, wgpu::RenderPipeline)>,
    mode_uniforms: Vec<wgpu::Buffer>,
    part_pipelines: Vec<usize>,
    part_modes: Vec<u32>,
    /// 每部件 vec4：色基 RGB + 独立帧 alpha 调制量。
    part_colors: Vec<wgpu::Buffer>,
    /// 逐部件层 alpha 帧字节的当前值（E-0303 契约 7／8）：初值＝`quantize_byte(层静态 alpha)`；带 KMTA 键轨的层
    /// 每帧由 [`Self::animate`] 采样改写（采样器返 `None` ⇒ 沿留），无 KMTA 的层恒为初值。空表＝非菜单构造
    /// （对局渲染沿用原承载，不走此面）。
    layer_bytes: Vec<u8>,
    /// 逐部件最近一次上传至 `part_colors[i]` 偏移 12 字节处的帧 alpha 调制量（E-0307 事实⑦ 1–2）：
    /// 与 `layer_bytes` 同生命周期（非菜单构造＝空）；脏门比较对象为本缓存而非同序列前后帧，
    /// 上传后同步回写，消除跨序列切换与构造期 `SEQS[0]` 初值死锁。
    uploaded_alpha: Vec<f32>,
    /// 帧 alpha 全量重写脏标记（E-0307 事实⑦ 1／3）：菜单构造期置真（确保首帧与当前活动序列/帧一致），
    /// [`Self::set_active_sequence`] 实际换序时置真并立即全量重写后清零。
    alpha_dirty: bool,
    /// 部件索引区间（与 `part_binds` 同序）。
    part_ranges: Vec<(u32, u32)>,
    part_binds: Vec<wgpu::BindGroup>,
    queue: wgpu::Queue,
    /// 刀10 动画面：骨架+绑定姿态网格快照（CPU 蒙皮逐帧重写顶点缓冲）。
    skeleton: Option<crate::render::anima::Skeleton>,
    bind_pose: Vec<[f32; 5]>,
    bind_bounds: super::clip_volume::Bounds,
    /// 组链解析产物（E-0260 ②消费+E-0276 事实④组合升级：GNDX 直索引+
    /// 几何集带选通+调色板构建侧**组员全员表**；`node_of_vertex`=带下标
    /// 审计兼容面）。
    vertex_nodes: crate::render::anima::VertexNodeMap,
    /// 管线目标格式（frame3d 组合层格式前置检消费）。
    format: wgpu::TextureFormat,
    /// 部件纹理槽表（frame3d 组合层缺纹理前置检消费；None=灰部件）。
    part_texture_slots: Vec<Option<usize>>,
    /// 纹理载荷数（槽表越界判据）。
    texture_count: usize,
    /// 顶点/索引总数（frame3d 空模型前置检消费）。
    vertex_total: usize,
    index_total: u32,
    // ── 多实例绘制面（2026-11-18 场景实体驱动链刀；E-0249×E-0235 消费）──
    /// 设备句柄（实例缓冲增长重建用；克隆=ARC 廉价）。
    device: wgpu::Device,
    /// 部件纹理视图（实例 bind group 重建用——与 `part_binds` 同序源）。
    part_tex_views: Vec<wgpu::TextureView>,
    /// 部件当前纹理 wrap 旗标低 2 位（与 `part_binds` 同序；`0x6f13c250`＋`FUN_6f0eb600`）。
    part_tex_wrap: Vec<u8>,
    /// 四档寻址采样器（下标=`wrap & 3`：bit0=U Repeat、bit1=V Repeat，缺位=ClampToEdge）。
    samplers: [wgpu::Sampler; 4],
    /// 深度灰阶 ramp 近端（构造相机 near——单/多实例共用）。
    tone_near: f32,
    /// 深度灰阶 ramp 远端（构造相机 far）。
    tone_far: f32,
    /// 实例 uniform 段缓冲（256B/段；容量不足增长重建）。
    instance_uniforms: wgpu::Buffer,
    /// 实例段容量（段数）。
    instance_capacity: usize,
    /// 部件×实例 bind group（binding 0=实例缓冲 dynamic offset）。
    instance_binds: Vec<wgpu::BindGroup>,
    /// GEOA 可见度表（逐部件，构造自 [`ModelMesh::geoset_alpha`]；
    /// [`Self::render`] 逐帧门控单一源——E-0235 刀8+E-0276 ②+E-0235 ㉗+
    /// E-0274 ③④+E-0302）。
    geoset_alpha: crate::render::geoset_anim::GeosetAlphaTable,
    /// 动画钟（帧内毫秒；[`Self::render_animated`]／
    /// [`Self::render_animated_in_sequence`] 写入，GEOA 门控的采样时刻；未推进=0）。
    anim_frame_ms: i64,
    /// 最近一帧的逐全局序列累加钟 time_g（与 `anim_frame_ms` 同帧；GEOA 门与切序重写共用；未推进=空）。
    anim_globals: Vec<u32>,
    /// 活动序列下标（E-0302 事实①②③：装载不选，态字节清零=SEQS[0]；
    /// 菜单路径无序列切换站）。
    active_sequence: usize,
    /// 逐部件层动画表（E-0303 契约 10 KMTF 翻页轨；菜单构造器以外的模型为空表）。
    layer_anim: crate::render::layer_anim::LayerAnimTable,
    /// 全部纹理视图（槽序＝`ModelMesh::texture_paths`；翻页换绑按槽取）。
    tex_views: Vec<wgpu::TextureView>,
    /// 1×1 白贴图视图（灰部件／无贴图回退）。
    white_view: wgpu::TextureView,
    /// 逐部件当前生效纹理槽（初值＝静态槽；翻页每帧改写）。
    part_tex_slot: Vec<Option<usize>>,
    /// 逐部件当前生效纹理的 TEXS 下标（初值＝层静态纹理号；翻页每帧改写）——逐趟带带内序的排序键
    /// （E-0274 事实④比较器主键「纹理对象指针」的文件域代理，2026-11-28 M2 追刀⑦）。
    part_tex_ids: Vec<u32>,
    /// 翻页换绑缓存：`(部件, 纹理槽, wrap)`→bind group（布局与静态部件绑组同形，只换纹理视图与采样器）。
    flip_binds: std::collections::HashMap<(usize, Option<usize>, u8), wgpu::BindGroup>,
    /// 逐顶点所属部件下标（与 `bind_pose` 同序，自 `ModelMesh::part_vertex_range` 展开；
    /// 逐帧 UV 纹理矩阵按部件取）。
    part_of_vertex: Vec<u16>,
    /// 逐帧看板输入（E-0302 第 59 轮修订契约 9／10：参考向量＋模型世界矩阵；节点旗标位组的看板四臂与
    /// 旗标位 0x40 修正的输入）。构造缺省＝无 CAMS 的界面态 `c=(0,0,−1)`；有相机的模型每帧经
    /// [`Self::set_facing`] 交入本帧相机对（`menuflow/window.rs`）。
    facing: crate::render::anima::Facing,
    /// 提交带刷新序开关（E-0303 事实⑲＋第 56 轮契约 9＋E-0291 事实①；2026-11-28 M2 追刀⑥／⑦）：
    /// `true`＝先画逐趟带件（设备混合档 <2）再画距离带件（≥2）；逐趟带**带内按 TEXS 下标升序**（比较器
    /// 主键的文件域代理，同键按登记序）——[`crate::render::drawpass::draw_order_bands_sorted`]。
    /// 构造缺省 `false`＝登记序；只给主菜单背景模型渲染器开启（运行期实证该模型走提交带；角层模型的
    /// 带路径未证、对局实体路径不走）。
    queue_bands: bool,
    // ── E-0304 增补四契约 v4：菜单模型批光照＋雾 ──
    /// 绑定姿态法线（与 `bind_pose` 同序）——逐顶点光照输入（经调色板线性臂蒙皮）。
    bind_normals: Vec<[f32; 3]>,
    /// 模型 LITE 灯表（仅菜单构造有内容；对局实体／审计构造＝空表）。
    lights: Vec<ShadeLight>,
    /// 逐部件菜单材质快照（旗标改写源——`set_scene_shading` 按记录位重算光照/雾门）。
    part_mats: Vec<MenuMaterial>,
    /// 场景着色开关：构造缺省关（现行承载）；主菜单背景渲染器经 [`Self::set_scene_shading`] 开启。
    shading_on: bool,
    /// 场景雾（CFog 值域＝`UI\MiscData.txt` `[MenuZFog]`；`None`＝有灯无雾）。
    fog: Option<SceneFog>,
    /// 当前 MVP（档 uniform 重写源——`set_view_proj`／`set_scene_shading` 同用）。
    mvp: Mat4,
    /// 最近一次写入顶点缓冲的逐顶点灯项（审计面：[`Self::last_vertex_lights`]）。
    last_light: Vec<[f32; 4]>,
    // ── E-0322：PRE2 粒子发射器 2（与模型几何集共享深度缓冲、同 pass 尾段绘制） ──
    /// 当前相机左手视矩阵（`look_at_d3d_z_up`；`set_camera` 同步）。
    camera_view: Mat4,
    /// 当前相机 NDC [0,1] 投影矩阵（`ndc_z_unit_range(perspective_e0295)`；`set_camera` 同步）。
    camera_proj: Mat4,
    /// 最近一次骨架求值得到的节点世界矩阵表（粒子发射器节点矩阵源）。
    last_world: Vec<crate::render::anima::Xform>,
    /// 最近一次 `animate` 的绝对轴时刻（`Some`=序列路径；`None`=旧整轨）。
    last_eval_t: Option<i64>,
    /// 最近一次 `animate`/`set_scene_shading` 采得的帧灯表（受光粒子源）。
    last_frame_lights: Vec<EngineLight>,
    /// 挂载的 PRE2 GPU 粒子系统（`None`＝无粒子或未挂载）。
    particles2: Option<crate::render::particle2::Particle2Gpu>,
}

impl Model3dRenderer {
    #[allow(dead_code)]
    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.bgl
    }

    /// 管线目标格式（frame3d 组合层格式前置检）。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 部件数（空模型判据之一）。
    pub fn part_count(&self) -> usize {
        self.part_texture_slots.len()
    }

    /// 与部件同序的设备混合档。
    pub fn part_blend_modes(&self) -> &[u32] {
        &self.part_modes
    }

    /// 已建混合档管线档集（去重序——结构审计面）。
    pub fn pipeline_modes(&self) -> Vec<u32> {
        let mut modes = Vec::new();
        for (state, _) in &self.pipelines {
            if !modes.contains(&state.mode) {
                modes.push(state.mode);
            }
        }
        modes
    }

    /// GEOA 可见度表（审计面；部件序同 `part_blend_modes`）。
    pub fn geoset_alpha_table(&self) -> &crate::render::geoset_anim::GeosetAlphaTable {
        &self.geoset_alpha
    }

    /// 当前动画钟下被 GEOA 门挡掉的部件下标表（审计面；活动序列=SEQS[0]）。
    pub fn geoset_hidden_parts(&self) -> Vec<usize> {
        self.geoset_alpha
            .hidden_parts(self.active_sequence, self.anim_frame_ms, &self.anim_globals)
    }

    /// 部件纹理槽表（Some(s) 须 s < [`Self::texture_payload_count`]——
    /// frame3d 缺纹理前置检；None=灰部件合法缺席）。
    pub fn part_texture_slots(&self) -> &[Option<usize>] {
        &self.part_texture_slots
    }

    /// 构造时纹理载荷数。
    pub fn texture_payload_count(&self) -> usize {
        self.texture_count
    }

    /// 顶点总数（空模型判据）。
    pub fn draw_vertex_count(&self) -> usize {
        self.vertex_total
    }

    /// 索引总数（空模型判据）。
    pub fn draw_index_count(&self) -> u32 {
        self.index_total
    }

    /// 蒙皮调色板带数=消费几何集数（E-0260 ② 结构化统计面；真档锚
    /// MainMenu3d=33/HeroArchMage=3）。
    pub fn palette_band_count(&self) -> usize {
        self.vertex_nodes.palette_members.len()
    }

    /// 蒙皮调色板条目总数=Σ逐几何集组数（E-0260 ② 结构化统计面；真档锚
    /// MainMenu3d=529/HeroArchMage=92）。
    pub fn palette_entry_total(&self) -> usize {
        self.vertex_nodes.palette_members.iter().map(Vec::len).sum()
    }

    /// 多骨组顶点计数（E-0276 事实④等权平均组合的审计面透传；真档锚
    /// MainMenu3d=910/HeroArchMage=274）。
    pub fn multi_group_vertices(&self) -> usize {
        self.vertex_nodes.multi_group_vertices
    }
}
