//! GPU 管线、部件状态、缓冲区和 shader 装配。

use std::borrow::Cow;

use crate::render::model_shading::SceneFog;
use crate::render::wgpu;

use super::animation::frame_alpha;
use super::mesh::part_of_vertex;
use super::shading::part_shading_flags;
use super::{
    look_at_d3d_z_up, look_at_z_up, mat_mul, ndc_z_unit_range, perspective, perspective_e0295,
    Mat4, MeshPart, Model3dRenderer, ModelMesh, SceneCamera, TexturePayload,
};

/// E-0303 ⑪–⑭：层0 的设备混合档、帧字节初值与 +0x04 渲染态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuMaterial {
    pub blend_mode: u32,
    pub layer_alpha: u8,
    pub render_flags: u32,
    /// 层 shading bit0（Unshaded）：引擎几何集绘制站按此走 `EMISSION=趟色、A&D=(0,0,0,趟色A)`
    /// （E-0304 契约 4；`FUN_6f13a5e0@0x6f13a65b` 的层旗 `&1` 测试）。
    pub unshaded: bool,
}

impl MenuMaterial {
    /// `render_flags`＝引擎组记录（`CMaterial+0x10`，0x24 步；第 65 轮称「槽条目」）+0x04 旗标——`FUN_6f13ca00`
    /// 逐层循环尾段 0x6f13cb7c..0x6f13cbd3 的真实字节执行读数（E-0303 第 70 轮增补事实 F，297 例）：
    /// `(filter==2→0x8) | (filter∈3..=6→0xA) | (shading&0x10) | (shading&0x20→0x2) | (shading&0x40→0x4) |
    /// (shading&0x80→0x8)`。深度写关闭位的 shading 来源是**位 7（0x80）**——判别指令 `test cl, cl; jns` 只看
    /// 低字节符号位；旧式 `(shading>>28)&8`（bit31）系只钉了 `or eax,8` 的地址、没钉其条件，2026-11-30 M4 勘正。
    pub fn from_layer(filter: u32, shading: u32, alpha: f32) -> Self {
        let blend_mode = match filter {
            1 => 1,
            2 => 2,
            3 | 4 => 3,
            5 => 4,
            _ => 0,
        };
        let render_flags = match filter {
            2 => 0x8,
            3..=6 => 0xa,
            _ => 0,
        } | (shading & 0x10)
            | ((shading & 0x20) >> 4)
            | ((shading & 0x40) >> 4)
            | ((shading & 0x80) >> 4);
        Self {
            blend_mode,
            layer_alpha: crate::render::geoset_anim::quantize_byte(alpha),
            render_flags,
            unshaded: shading & 0x1 != 0,
        }
    }
}

impl Default for MenuMaterial {
    fn default() -> Self {
        Self::from_layer(0, 0, 1.0)
    }
}

/// 深度比较函数（部件管线态；审计面枚举 [`PartDepthState`]）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthCompare {
    Always,
    Less,
    LessEqual,
}

impl DepthCompare {
    fn wgpu(self) -> wgpu::CompareFunction {
        match self {
            Self::Always => wgpu::CompareFunction::Always,
            Self::Less => wgpu::CompareFunction::Less,
            Self::LessEqual => wgpu::CompareFunction::LessEqual,
        }
    }
}

/// 部件深度/剔除态（审计面：[`Model3dRenderer::part_depth_states`] 的逐部件投影）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartDepthState {
    pub compare: DepthCompare,
    pub write: bool,
    pub cull_back: bool,
}

/// 菜单路径设备基态（E-0303 事实⑭勘误，2026-11-28 M2 追刀⑦；
/// `evidence/summaries/e0303-devstate-polarity.txt`）：引擎 CGxDevice 基类构造把基态掩码 `[ctx+0x388]`
/// 置 0x7f（深度比较/深度写/剔除全开），此后只经全局包装 `FUN_6f0e3480` 改写过位 0（光照）——深度三位
/// 终身恒开。
/// **剔除位＝引擎同值**（E-0303 第 70 轮「CULL 承载契约」，2026-11-30 M4 消费；
/// `evidence/summaries/e0303-devstate-cull-ev.txt`）：引擎全程不调 glFrontFace／glCullFace（导入表与镜像
/// 名串双通道），正面取 GL 缺省 CCW、剔除面 BACK；正面判据（顶点序＝PVTX 索引序）＝透视相机路
/// `dot((v1−v0)×(v2−v0), eye−v0) > 0`、正交路绕序法向 z `> 0`。产品管线以 `FrontFace::Ccw`＋`Face::Back`
/// 承载——枚举口径由 `tests/menu_cull_e0303.rs` 的两条验收三角形（引擎真实字节执行读数）数值钉死，
/// 不凭「GL 缺省＝wgpu 缺省」的类比。旧「剔除位产品承载关」就此作废。
const MENU_BASE_STATE: PartDepthState = PartDepthState {
    compare: DepthCompare::LessEqual,
    write: true,
    cull_back: true,
};

/// 菜单材质的组记录 +0x04 旗标 → 有效渲染态（E-0303 事实⑭勘误）：设备差分体 `FUN_6f0eaa60` 的位值
/// `v = bit(基态) ∧ ¬bit(旗)`——旗标是**关闭掩码**（bit2＝shading 0x40 关深度比较、bit3＝filter 2／3..6 或
/// shading 位 7〔0x80〕关深度写、bit4＝shading 0x10 TwoSided 关剔除）；**旗 0＝零覆盖＝走基态**。
pub fn menu_effective_state(flags: u32) -> PartDepthState {
    PartDepthState {
        compare: if flags & 0x4 == 0 {
            MENU_BASE_STATE.compare
        } else {
            DepthCompare::Always
        },
        write: MENU_BASE_STATE.write && flags & 0x8 == 0,
        cull_back: MENU_BASE_STATE.cull_back && flags & 0x10 == 0,
    }
}

/// 对局实体路径的设备有效态（HUD-CONSOLEFIX 2026-12-14 R329）。
///
/// 设备态机式不分菜单/对局——逐 draw 渲染态是逐件绝对量（事实㊻：基态 ∧ ¬本件旗；
/// 位映射事实㊼：bit2 关深度比较→`GL_ALWAYS`〔否则基态 `GL_LEQUAL`〕、bit3 关深度写；
/// 旗式事实㊽：`filter=2→|8`、`filter∈{3..6}→|0xA`、`shading 0x40→|4`、`shading 0x80→|8`）。
/// 故深度比较/深度写两位与 [`menu_effective_state`] 同式。
///
/// **CULL 位沿留关（不越界）**：CULL 承载契约（第 70 轮）的正面判据验收向量只覆盖菜单
/// 相机路（透视 `dot((v1−v0)×(v2−v0), eye−v0) > 0`／正交绕序法向 z），对局视图基
/// （[`look_at_d3d_z_up`]）与实例世界矩阵下的屏面绕序符号未验收——对局开剔除属独立刀。
pub fn world_effective_state(flags: u32) -> PartDepthState {
    let menu = menu_effective_state(flags);
    PartDepthState {
        compare: menu.compare,
        write: menu.write,
        cull_back: false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct PartPipeline {
    pub(super) mode: u32,
    pub(super) state: PartDepthState,
}

impl PartPipeline {
    /// 部件→管线态（档 uniform 的 `alpha_ref` 与混合对按 `mode` 取）。
    ///
    /// **混合档单一源**（E-0303 第 52 轮落码契约 4；HUD-CONSOLEFIX 2026-12-14 R329 把
    /// 对局支并入同一契约）：设备混合档 `fmt = M(层0 filter_mode)`，
    /// `M={0→0, 1→1, 2→2, 3→3, 4→3, 5→4, >5→0}`（跳转表 `@0x6f13cc04` 字节级；写方
    /// `FUN_6f13ca00`）——由 [`MenuMaterial::from_layer`] 单一源承载，菜单/对局两构造器
    /// 同值（`ModelMesh::build` 对局域同样逐部件建 `menu_material`）。
    ///
    /// 旧对局支 `filter_mode & !1` 剥位承载（契约 4 明令「废除」的在库欠账）的后果：
    /// filter 1（Transparent，树叶/树枝镂空）退档 0＝alpha test 关 ⇒透明区画成实色片；
    /// filter 3（Additive 加色）退档 2＝加色件按普通 alpha 混合（加色贴图 α 多为全 255、
    /// 无光处 RGB=0 ⇒整片不透明黑）。
    ///
    /// **深度态**：菜单＝[`menu_effective_state`]（第 70 轮验收）；对局＝
    /// [`world_effective_state`]（深度比较/写两位同式，CULL 沿留关）。
    fn for_part(part: &MeshPart, menu_materials: bool) -> Self {
        if menu_materials {
            // Bits 0/1 stay in the material record; E-0303 menu evidence
            // does not call for lighting or fog contributions on this path.
            Self {
                mode: part.menu_material.blend_mode,
                state: menu_effective_state(part.menu_material.render_flags),
            }
        } else {
            Self {
                mode: part.menu_material.blend_mode,
                state: world_effective_state(part.menu_material.render_flags),
            }
        }
    }

    pub(super) fn alpha_ref(self) -> f32 {
        // E-0234 m2：档0禁用 alpha test；其余档 GL_GREATER。
        if self.mode == 0 {
            -1.0
        } else {
            crate::render::device::alpha_test_ref_e0234(self.mode).expect("valid blend mode")
        }
    }
}

/// 顶点步长（字节）：`{pos3,uv2,light4}`＝9×f32。
pub(super) const VERTEX_STRIDE: u64 = 36;
fn instance_material_bind(
    device: &wgpu::Device,
    bgl: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    color: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("war3-model3d-inst-bg"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer,
                    offset: 0,
                    size: Some(
                        std::num::NonZero::new(UNIFORM_BYTES as u64).expect("uniform 段有效负载"),
                    ),
                }),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: color.as_entire_binding(),
            },
        ],
    })
}

/// 档 uniform 有效负载（字节）：MVP 64＋tone 双 float＋alpha_ref＋垫（80）＋雾四元（16）＋雾色四元（16）。
pub(super) const UNIFORM_BYTES: usize = 112;

/// 实例 uniform 段步长（256B 对齐——uniform dynamic offset 绑定粒度）。
pub(super) const INSTANCE_UNIFORM_STRIDE: u64 = 256;

const SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4f,
    tone_near: f32,
    tone_far: f32,
    // alpha 测试阈值（E-0234 m2：glAlphaFunc(GL_GREATER, ref×1/255)——
    // 混合档管线 ref=ALPHA_REF[档]/255；不透明管线=-1.0 恒过）。
    alpha_ref: f32,
    _pad: f32,
    // E-0304 契约 5：雾＝x 起点／y 终点／z 密度／w 模式（0 线性·1 EXP·2 EXP2）。
    fog: vec4f,
    fog_color: vec4f,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
// rgb=色基 RGB；w=层 alpha × KGAO 的帧字节调制量，非色基 alpha。
// flags：x=Unshaded（EMISSION=趟色）、y=光照开（记录 bit0 清）、z=雾开（记录 bit1 清）——E-0304。
// ext：x=本部件混合档的 alpha 测试阈值（逐部件绝对量，HUD-CONSOLEFIX 2026-12-14 R329）——
// 见 `fs` 内 `alpha_ref` 取值说明。
struct PartMat {
    modulation: vec4f,
    flags: vec4f,
    ext: vec4f,
};
@group(0) @binding(3) var<uniform> part: PartMat;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) depth: f32,
    @location(1) uv: vec2f,
    // E-0304 契约 3：逐顶点灯项（rgb=漫反射和，a=alpha 路）；GL_SMOOTH 语义＝随其他顶点数据插值。
    @location(2) light: vec4f,
};

@vertex
fn vs(@location(0) position: vec3f, @location(1) uv: vec2f, @location(2) light: vec4f) -> VsOut {
    var out: VsOut;
    let clip = u.mvp * vec4f(position, 1.0);
    out.pos = clip;
    out.depth = clip.w;
    out.uv = uv;
    out.light = light;
    return out;
}

// 实例化入口：MVP 由逐实例顶点流（instance_uniforms 段首 64B）供给；uniform
// 其余字段（tone/fog/alpha_ref）在同一渲染器的所有实例段内恒等，故绑定偏移
// 0 的共享 uniform 即可。与 `vs` 的矩阵乘法逐位同式（同为 `mvp * vec4`）。
@vertex
fn vs_instanced(
    @location(0) position: vec3f,
    @location(1) uv: vec2f,
    @location(2) light: vec4f,
    @location(3) m0: vec4f,
    @location(4) m1: vec4f,
    @location(5) m2: vec4f,
    @location(6) m3: vec4f,
) -> VsOut {
    var out: VsOut;
    let mvp = mat4x4f(m0, m1, m2, m3);
    let clip = mvp * vec4f(position, 1.0);
    out.pos = clip;
    out.depth = clip.w;
    out.uv = uv;
    out.light = light;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    // E-0304 契约 3/4＋2026-12-02 勘误（GL 1.2.1 §2.13.1/§2.13.7）：灯项 RGB×材质 A&D RGB，
    // alpha 恒取材质 d_cm.a（part.modulation.a，光照不改 alpha），后含 alpha 钳 [0,1]；
    // Unshaded 层仅 EMISSION=趟色（A&D=(0,0,0,趟色A) 无灯项）；光照关（记录 bit0 置）＝灯项恒等（现行承载）。
    var lv = in.light;
    if (part.flags.y < 0.5) {
        lv = vec4f(1.0);
    }
    let lit_unclamped = vec4f(
        mix(lv.rgb * part.modulation.rgb, part.modulation.rgb, part.flags.x),
        part.modulation.a,
    );
    let lit = clamp(lit_unclamped, vec4f(0.0), vec4f(1.0));
    // 纹理 MODULATE（再钳 [0,1]）。
    let texel = textureSample(tex, samp, in.uv);
    var rgb = clamp(texel.rgb * lit.rgb, vec3f(0.0), vec3f(1.0));
    let alpha = clamp(texel.a * lit.a, 0.0, 1.0);
    // E-0304 契约 5（GL 1.2.1 §3.10）：雾混 post-texturing 色、只改 RGB；z=片元视空间深度（clip.w）。
    if (part.flags.z > 0.5) {
        var f: f32;
        if (u.fog.w < 0.5) {
            f = (u.fog.y - in.depth) / (u.fog.y - u.fog.x);
        } else if (u.fog.w < 1.5) {
            f = exp(-u.fog.z * in.depth);
        } else {
            let d = u.fog.z * in.depth;
            f = exp(-d * d);
        }
        f = clamp(f, 0.0, 1.0);
        rgb = f * rgb + (1.0 - f) * u.fog_color.rgb;
    }
    // E-0303 契约7 / E-0274③：调制先于 E-0234 的 GL_GREATER 门与混合。
    // alpha test 阈值＝逐部件绝对量（E-0234 m：`FUN_6f0eb230` 单元环按本趟设备混合档取
    // ref——档 0 禁用、档 1=192/255、档 2/3=4/255）。承载分两路，取大值即本部件档位值：
    //   - 单模型路（菜单）：`u.alpha_ref`＝本管线档位值（`mode_uniforms`，`set_scene_shading` 重写）；
    //   - 实例路（对局世界模型）：uniform 段为实例共享、无逐部件位——`u.alpha_ref` 是段内
    //     哨兵（-1.0），逐部件值由 `part.ext.x` 承载（部件缓冲逐部件独立）。旧承载「段内
    //     alpha_ref=0.0 近似恒过〔仅 a==0 丢弃〕」致 Transparent 件（档 1）实例路 alpha test
    //     实际关闭＝镂空面画成实片（HUD-CONSOLEFIX 2026-12-14 R329）。
    //   两路 `max(u.alpha_ref, part.ext.x)` 恒＝本部件档位 ref（菜单两值同源逐位相等）。
    let alpha_ref = max(u.alpha_ref, part.ext.x);
    if (alpha <= alpha_ref) {
        discard;
    }
    return vec4f(rgb, alpha);
}
"#;

impl Model3dRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
    ) -> Self {
        Self::with_skeleton(
            device,
            queue,
            format,
            mesh,
            camera,
            textures,
            None,
            crate::render::anima::VertexNodeMap::default(),
        )
    }

    /// 刀10 全参构造：骨架在场=CPU 蒙皮逐帧动画（`render_animated`）；
    /// `vertex_nodes`=组链解析产物（E-0260 ②消费+E-0276 事实④组合升级：
    /// GNDX 直索引+几何集带选通+调色板构建侧**组员全员表**；
    /// `node_of_vertex` 面保持审计兼容）。
    #[allow(clippy::too_many_arguments)]
    pub fn with_skeleton(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
        skeleton: Option<crate::render::anima::Skeleton>,
        vertex_nodes: crate::render::anima::VertexNodeMap,
    ) -> Self {
        Self::with_materials(
            device,
            queue,
            format,
            mesh,
            camera,
            textures,
            skeleton,
            vertex_nodes,
            false,
        )
    }

    /// 菜单背景与角层的模型材质路径（E-0303）。
    #[allow(clippy::too_many_arguments)]
    pub fn with_menu_skeleton(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
        skeleton: Option<crate::render::anima::Skeleton>,
        vertex_nodes: crate::render::anima::VertexNodeMap,
    ) -> Self {
        Self::with_materials(
            device,
            queue,
            format,
            mesh,
            camera,
            textures,
            skeleton,
            vertex_nodes,
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn with_materials(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
        skeleton: Option<crate::render::anima::Skeleton>,
        vertex_nodes: crate::render::anima::VertexNodeMap,
        menu_materials: bool,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-model3d"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-model3d-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        // 实例段 dynamic offset（2026-11-18 场景实体驱动链刀：
                        // 多实例单 pass 绘制——段步长 [`INSTANCE_UNIFORM_STRIDE]）。
                        has_dynamic_offset: true,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    // 逐部件色基 RGB（E-0303 运行期注记：静态色施加实测——
                    // GL_MODULATE 语义 texel.rgb×基色；缺省白=恒等）。
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pll = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-model3d-pll"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let gl_factor = |c: u32| match c {
            0x1 => wgpu::BlendFactor::One,
            0x302 => wgpu::BlendFactor::SrcAlpha,
            0x303 => wgpu::BlendFactor::OneMinusSrcAlpha,
            0x306 => wgpu::BlendFactor::Dst,
            0x300 => wgpu::BlendFactor::Src,
            _ => wgpu::BlendFactor::Zero,
        };
        const WORLD_VERTEX_ATTRS: &[wgpu::VertexAttribute] = &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 12,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 20,
                shader_location: 2,
            },
        ];
        const WORLD_INSTANCE_ATTRS: &[wgpu::VertexAttribute] = &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 0,
                shader_location: 3,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 16,
                shader_location: 4,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 32,
                shader_location: 5,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 48,
                shader_location: 6,
            },
        ];
        let make_pipeline = |state: PartPipeline, instanced: bool| {
            let blend_state = (state.mode != 0).then(|| {
                let (src, dst) =
                    crate::render::device::blend_pair_e0234(state.mode).expect("valid blend mode");
                let color = wgpu::BlendComponent {
                    src_factor: gl_factor(src),
                    dst_factor: gl_factor(dst),
                    operation: wgpu::BlendOperation::Add,
                };
                wgpu::BlendState {
                    color,
                    alpha: if menu_materials {
                        // glBlendFunc applies to RGBA; GL_*_COLOR uses the alpha
                        // component when evaluating the alpha blend equation.
                        wgpu::BlendComponent {
                            src_factor: if src == 0x306 {
                                wgpu::BlendFactor::DstAlpha
                            } else {
                                gl_factor(src)
                            },
                            dst_factor: if dst == 0x300 {
                                wgpu::BlendFactor::SrcAlpha
                            } else {
                                gl_factor(dst)
                            },
                            operation: wgpu::BlendOperation::Add,
                        }
                    } else {
                        wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        }
                    },
                }
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("war3-model3d-pipeline"),
                layout: Some(&pll),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(if instanced { "vs_instanced" } else { "vs" }),
                    buffers: if instanced {
                        &[
                            Some(wgpu::VertexBufferLayout {
                                // E-0304：{pos3,uv2,light4}＝36B（原 20B＋逐顶点灯项）。
                                array_stride: VERTEX_STRIDE,
                                step_mode: wgpu::VertexStepMode::Vertex,
                                attributes: WORLD_VERTEX_ATTRS,
                            }),
                            Some(wgpu::VertexBufferLayout {
                                // 实例段首 64B＝MVP；步长=实例 uniform 段步长。
                                array_stride: INSTANCE_UNIFORM_STRIDE,
                                step_mode: wgpu::VertexStepMode::Instance,
                                attributes: WORLD_INSTANCE_ATTRS,
                            }),
                        ]
                    } else {
                        &[Some(wgpu::VertexBufferLayout {
                            // E-0304：{pos3,uv2,light4}＝36B（原 20B＋逐顶点灯项）。
                            array_stride: VERTEX_STRIDE,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: WORLD_VERTEX_ATTRS,
                        })]
                    },
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    // E-0303 第 70 轮「CULL 承载契约」：引擎不调 glFrontFace／glCullFace ⇒ 正面＝GL 缺省 CCW、剔除面＝BACK。
                    // `FrontFace::Ccw` 在本管线上的口径由 `tests/menu_cull_e0303.rs` 的两条验收三角形（引擎真实字节执行
                    // 读数）数值钉死：引擎正面者开剔除后存活、交换绕序者被剔除（WARP）。`cull_mode` 只对菜单路径的
                    // 非 TwoSided 件为 Some（`menu_effective_state`）；对局实体管线恒 None。
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: state.state.cull_back.then_some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(state.state.write),
                    depth_compare: Some(state.state.compare.wgpu()),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: blend_state,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let mut states: Vec<PartPipeline> = Vec::new();
        let part_pipelines: Vec<usize> = mesh
            .parts
            .iter()
            .map(|part| {
                let state = PartPipeline::for_part(part, menu_materials);
                if let Some(i) = states.iter().position(|s| *s == state) {
                    i
                } else {
                    states.push(state);
                    states.len() - 1
                }
            })
            .collect();
        let part_modes = part_pipelines.iter().map(|&i| states[i].mode).collect();
        let pipelines: Vec<(PartPipeline, wgpu::RenderPipeline)> = states
            .iter()
            .map(|&s| (s, make_pipeline(s, false)))
            .collect();
        let instanced_pipelines: Vec<(PartPipeline, wgpu::RenderPipeline)> = states
            .iter()
            .map(|&s| (s, make_pipeline(s, true)))
            .collect();
        let mut vbytes = Vec::with_capacity(mesh.vertices.len() * VERTEX_STRIDE as usize);
        for v in &mesh.vertices {
            for f in v {
                vbytes.extend_from_slice(&f.to_le_bytes());
            }
            // 灯项初值 0：着色未开时着色器按旗取恒等；开启时整带重写（set_scene_shading／animate）。
            vbytes.extend_from_slice(&[0u8; 16]);
        }
        let mut ibytes = Vec::with_capacity(mesh.indices.len() * 4);
        for n in &mesh.indices {
            ibytes.extend_from_slice(&n.to_le_bytes());
        }
        let vertex_buffer = make_buffer(
            device,
            queue,
            "war3-model3d-vb",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &vbytes,
        );
        let index_buffer = make_buffer(
            device,
            queue,
            "war3-model3d-ib",
            wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            &ibytes,
        );
        let mvp = mat_mul(
            &perspective(camera.fov, 800.0 / 600.0, camera.near, camera.far),
            &look_at_z_up(camera.eye, camera.at),
        );
        // 逐档 uniform（E-0234 m2：档 0 双 Disable=alpha_ref −1.0 恒过；
        // 档 k=ALPHA_REF[k]/255——glAlphaFunc(GL_GREATER, …) 实参面）。雾四元＝缺省无雾
        // （E-0304：set_scene_shading 交入后整段重写）。
        let mode_uniforms: Vec<wgpu::Buffer> = states
            .iter()
            .map(|&state| {
                let udata = uniform_bytes(&mvp, camera.near, camera.far, state.alpha_ref(), None);
                make_buffer(
                    device,
                    queue,
                    "war3-model3d-ub",
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    &udata,
                )
            })
            .collect();
        // 采样器四档（E-0235＋`0x6f13c250`＋`FUN_6f0eb600`：TEXS.flags bit0=WrapWidth→U Repeat、
        // bit1=WrapHeight→V Repeat，缺位=CLAMP_TO_EDGE；LINEAR 单层）。
        let mk_sampler = |wrap: u8| {
            let mode = |repeat: bool| {
                if repeat {
                    wgpu::AddressMode::Repeat
                } else {
                    wgpu::AddressMode::ClampToEdge
                }
            };
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("war3-model3d-samp"),
                address_mode_u: mode(wrap & 1 != 0),
                address_mode_v: mode(wrap & 2 != 0),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                ..Default::default()
            })
        };
        let samplers = [mk_sampler(0), mk_sampler(1), mk_sampler(2), mk_sampler(3)];
        let mut tex_views: Vec<wgpu::TextureView> = Vec::new();
        for t in textures {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("war3-model3d-tex"),
                size: wgpu::Extent3d {
                    width: t.width,
                    height: t.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &t.rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(t.width * 4),
                    rows_per_image: Some(t.height),
                },
                wgpu::Extent3d {
                    width: t.width,
                    height: t.height,
                    depth_or_array_layers: 1,
                },
            );
            tex_views.push(tex.create_view(&wgpu::TextureViewDescriptor::default()));
        }
        // 白贴图垫（灰部件退化=纯深度 ramp）。
        let white = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-model3d-white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &white,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let white_view = white.create_view(&wgpu::TextureViewDescriptor::default());
        let mut part_ranges = Vec::new();
        let mut part_binds = Vec::new();
        let mut part_tex_views = Vec::new();
        let mut part_tex_wrap = Vec::new();
        // 逐部件色基 RGB 缓冲（E-0303 运行期注记=静态色施加实测；
        // GL_MODULATE 语义=texel×基色，缺省白恒等）。
        let material_alpha = menu_materials || mesh.layer_anim.world_tracks();
        let mut uploaded_alpha = if material_alpha {
            Vec::with_capacity(mesh.parts.len())
        } else {
            Vec::new()
        };
        let part_colors: Vec<wgpu::Buffer> = mesh
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let rgb = mesh.geoset_alpha.base_color_at(i);
                let alpha = if material_alpha {
                    frame_alpha(
                        part.menu_material.layer_alpha,
                        mesh.geoset_alpha.byte_at(i, 0, 0, &[]),
                    )
                } else {
                    1.0
                };
                if material_alpha {
                    uploaded_alpha.push(alpha);
                }
                let mut bytes = Vec::with_capacity(48);
                for v in [
                    rgb[0] as f32 / 255.0,
                    rgb[1] as f32 / 255.0,
                    rgb[2] as f32 / 255.0,
                    alpha,
                ] {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
                // E-0304 旗标四元：着色未开（构造缺省）＝光照关/雾关；set_scene_shading 按部件渲染态旗改写。
                for v in part_shading_flags(&part.menu_material, false, false) {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
                // ext 四元（HUD-CONSOLEFIX R329）：x=本部件管线档位的 alpha test 阈值
                // （实例路的逐部件承载——见 SHADER `alpha_ref` 注）。
                for v in [pipelines[part_pipelines[i]].0.alpha_ref(), 0.0, 0.0, 0.0] {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
                make_buffer(
                    device,
                    queue,
                    "war3-model3d-part-col",
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    &bytes,
                )
            })
            .collect();
        for (part_i, (part, &mi)) in mesh.parts.iter().zip(&part_pipelines).enumerate() {
            let view = match part.texture_slot {
                Some(s) => tex_views.get(s).unwrap_or(&white_view),
                None => &white_view,
            };
            let wrap = part.texture_wrap & 3;
            part_ranges.push(part.index_range);
            part_tex_views.push(view.clone());
            part_tex_wrap.push(wrap);
            part_binds.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-model3d-bg"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: mode_uniforms[mi].as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&samplers[wrap as usize]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: part_colors[part_i].as_entire_binding(),
                    },
                ],
            }));
        }
        // 实例段缓冲初建（16 段=4KB；增长重建见 write_instance_uniforms）。
        let instance_capacity = 16usize;
        let instance_uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-model3d-inst-ub"),
            size: INSTANCE_UNIFORM_STRIDE * instance_capacity as u64,
            // VERTEX：同一缓冲作实例化顶点流（段首 64B＝MVP）供 `vs_instanced` 读。
            usage: wgpu::BufferUsages::UNIFORM
                | wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let instance_binds: Vec<wgpu::BindGroup> = part_tex_views
            .iter()
            .zip(&part_tex_wrap)
            .zip(&part_colors)
            .map(|((view, &wrap), color)| {
                instance_material_bind(
                    device,
                    &bgl,
                    &instance_uniforms,
                    view,
                    &samplers[wrap as usize],
                    color,
                )
            })
            .collect();
        Self {
            bgl,
            vertex_buffer,
            index_buffer,
            pipelines,
            instanced_pipelines,
            mode_uniforms,
            part_pipelines,
            part_modes,
            part_ranges,
            part_binds,
            queue: queue.clone(),
            skeleton,
            bind_pose: mesh.vertices.clone(),
            bind_bounds: super::super::clip_volume::Bounds::from_points(
                mesh.vertices.iter().map(|v| [v[0], v[1], v[2]]),
            ),
            vertex_nodes,
            format,
            part_colors,
            // 层 alpha 帧字节初值＝quantize_byte(层静态 alpha)（E-0303 契约 7）；静态材质路径保留空表。
            layer_bytes: if material_alpha {
                mesh.parts
                    .iter()
                    .map(|p| p.menu_material.layer_alpha)
                    .collect()
            } else {
                Vec::new()
            },
            uploaded_alpha,
            alpha_dirty: material_alpha,
            part_texture_slots: mesh.parts.iter().map(|p| p.texture_slot).collect(),
            texture_count: textures.len(),
            vertex_total: mesh.vertices.len(),
            index_total: mesh.indices.len() as u32,
            device: device.clone(),
            part_tex_views,
            part_tex_wrap,
            samplers,
            tone_near: camera.near,
            tone_far: camera.far,
            instance_uniforms,
            instance_capacity,
            instance_binds,
            geoset_alpha: mesh.geoset_alpha.clone(),
            anim_frame_ms: 0,
            anim_globals: Vec::new(),
            active_sequence: 0,
            part_tex_slot: mesh.parts.iter().map(|p| p.texture_slot).collect(),
            part_tex_ids: (0..mesh.parts.len())
                .map(|i| mesh.layer_anim.static_texture_id(i))
                .collect(),
            layer_anim: mesh.layer_anim.clone(),
            tex_views,
            white_view,
            flip_binds: std::collections::HashMap::new(),
            part_of_vertex: part_of_vertex(mesh),
            facing: crate::render::anima::Facing::no_camera(),
            queue_bands: false,
            bind_normals: mesh.normals.clone(),
            lights: mesh.lights.clone(),
            part_mats: mesh.parts.iter().map(|p| p.menu_material).collect(),
            shading_on: false,
            fog: None,
            mvp,
            last_light: Vec::new(),
            camera_view: look_at_d3d_z_up(camera.eye, camera.at),
            camera_proj: ndc_z_unit_range(&perspective_e0295(
                camera.fov,
                800.0 / 600.0,
                camera.near,
                camera.far,
            )),
            last_world: Vec::new(),
            last_eval_t: None,
            last_frame_lights: Vec::new(),
            particles2: None,
        }
    }

    pub(super) fn make_instance_material_bind(
        &self,
        buffer: &wgpu::Buffer,
        part: usize,
    ) -> wgpu::BindGroup {
        instance_material_bind(
            &self.device,
            &self.bgl,
            buffer,
            &self.part_tex_views[part],
            &self.samplers[self.part_tex_wrap[part] as usize],
            &self.part_colors[part],
        )
    }

    /// 部件绑组（纹理槽 `slot`；None＝白贴图垫）——与构造期静态部件绑组同形（binding 0＝档 uniform、
    /// 1＝纹理视图、2＝采样器、3＝部件色基），第 53 轮的 bind group 布局不动。
    pub(super) fn make_part_bind(
        &self,
        part: usize,
        slot: Option<usize>,
        wrap: u8,
    ) -> wgpu::BindGroup {
        let view = slot
            .and_then(|s| self.tex_views.get(s))
            .unwrap_or(&self.white_view);
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-model3d-bg-flip"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.mode_uniforms[self.part_pipelines[part]].as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.samplers[(wrap & 3) as usize]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.part_colors[part].as_entire_binding(),
                },
            ],
        })
    }
}

/// 档 uniform 有效负载（[`UNIFORM_BYTES`]＝112B）：MVP＋tone 双 float＋alpha_ref＋垫＋雾四元（x 起点／
/// y 终点／z 密度／w 模式）＋雾色四元（E-0304 契约 5；`None`＝无雾占位——雾门关时着色器不读）。
pub(super) fn uniform_bytes(
    mvp: &Mat4,
    tone_near: f32,
    tone_far: f32,
    alpha_ref: f32,
    fog: Option<&SceneFog>,
) -> Vec<u8> {
    let mut udata = Vec::with_capacity(UNIFORM_BYTES);
    for f in mvp {
        udata.extend_from_slice(&f.to_le_bytes());
    }
    udata.extend_from_slice(&tone_near.to_le_bytes());
    udata.extend_from_slice(&tone_far.to_le_bytes());
    udata.extend_from_slice(&alpha_ref.to_le_bytes());
    udata.extend_from_slice(&0.0f32.to_le_bytes());
    let (start, end, density, mode) = match fog {
        Some(f) => (f.start, f.end, f.density, f.mode as f32),
        None => (0.0, 1.0, 0.0, 0.0),
    };
    for v in [start, end, density, mode] {
        udata.extend_from_slice(&v.to_le_bytes());
    }
    let rgb = fog.map_or([0.0; 3], |f| f.color);
    for v in [rgb[0], rgb[1], rgb[2], 1.0] {
        udata.extend_from_slice(&v.to_le_bytes());
    }
    debug_assert_eq!(udata.len(), UNIFORM_BYTES);
    udata
}

/// E-0304 部件旗标四元（`PartMat.flags`）：x=Unshaded（EMISSION=趟色）、y=光照开、z=雾开。设备有效态＝

fn make_buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    usage: wgpu::BufferUsages,
    data: &[u8],
) -> wgpu::Buffer {
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: data.len().max(1) as u64,
        usage,
        mapped_at_creation: false,
    });
    if !data.is_empty() {
        queue.write_buffer(&buf, 0, data);
    }
    buf
}
