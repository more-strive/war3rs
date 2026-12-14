//! GPU 呈现后端：WGSL 着色器+几何装配+纹理分批（TextureRun/MAX_QUADS_PER_BATCH）+FramePipeline（E-0216 呈现环）。
use super::*;
use crate::render::texture::ui_sampler_descriptor;

// ─────────────────────────
// 多 quad 批管线（S1 BlitPipeline 同族；WARP 离屏验证 + 在窗内容钩子共用）
// ─────────────────────────

mod draw;
mod geometry;
mod shader;
mod submit_audit;

pub use geometry::*;
use shader::shader_src;
pub use submit_audit::*;

/// 帧树多 quad 批管线：顶点（NDC pos + UV + 顶点色，CPU 预换算）逐 quad
/// 四角 + 六索引；**采样=E-0223⑤ UI 生产端契约**（LINEAR min/mag+`&0x10`
/// 单层禁 mip→lod 钳 [0,0]，经 [`crate::render::texture::ui_sampler_descriptor`]
/// 单源；寻址平铺位 0xC→双轴 REPEAT、缺省双轴 CLAMP_TO_EDGE——扩展活路径
/// 同形）；**sRGB 目标=写侧 encode 抵消变体**（[`SHADER_FS_SRGB`]：原版
/// 固定管线无帧缓冲 gamma，呈现值不随目标格式 sRGB 性漂移）。
/// **混合=逐纹理 AlphaMode 消费（E-0223⑤ 语义×E-0234 表对）**：mode 0
/// （DISABLE）＝不透明管（混合/alpha test 双关）；mode 2（BLEND）＝
/// RGB `(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`+α 通道覆盖累加
/// `(ONE, ONE_MINUS_SRC_ALPHA)`（UI-BLEND-A-FIX-W：目标 α＝覆盖度，两段
/// 合成 RGB 等价充要条件——E-0223 注记六载体框架延伸）+alpha test ref
/// 4/255 discard（E-0234 混合/alpha 六表族档 2 零桥钉值，
/// `blend_pair_e0234`/`alpha_test_ref_e0234` 单源）；mode 1（ALPHAKEY）＝
/// 档 2 同因子对+ref 192/255 discard、mode 3（ADD）＝(SRC_ALPHA, ONE)
/// 加色+α 不贡献覆盖度（RENDER-EV-90-C，见 [`FramePipeline`] 字段注）。
/// mode 经
/// [`DrawList::texture_modes`] 逐纹理携带（空/短表＝全 0＝旧「混合关闭」
/// 行为——外部手构列表缺省）。
/// **批链收口（E-0223 RENDER-EV-84a 事实①–⑤）**：未决⑤a「UI 批 flush 体
/// （AlphaMode→GL 状态 setter）零体」读法推翻——施加体存在＝`FUN_6f0c0260`
/// （唯一 caller＝`FUN_6f0b7c90`＝CSimpleTop〔COL 0x6fa6f914／主表
/// 0x6f95c768〕槽12 编排：+0x194 注册链回调汇入→槽内 qsort 按纹理池句柄
/// 聚批〔比较器 `FUN_6f0c1470`＝`*a−*b`〕→逐槽 flush）→设备槽38
/// （`FUN_6f0e34b0`）暂存→ctx+0x3a0→predraw `FUN_6f0eb230`
/// glBlendFunc/glAlphaFunc 施加；本层 mode 2＝引擎档 2 精确同值（RGB
/// 对/alpha ref 零桥钉值）。批记录（0x1C）＝{+0x00 纹理池句柄, +0x04 顶点
/// 缓存, +0x08 UV, +0x0C AlphaMode, +0x10 色指针, +0x14 3D 深度测试使能旗
/// `[CSimpleRegion+0x7c]&2`, +0x18 归一化 NDC 深度 `[CSimpleRegion+0x80]`
/// 〔ctor 缺省 `1.0f`〕}（RENDER-EV-95 事实② 勘正 EV84a「平铺位/尺度」
/// 误名；本层 `texture_flags` 承载的是 `FUN_6f0c11e0` UI 采样寻址平铺位
/// `0xC`，与 `rec+0x14` 不同域）——本层逐纹理 `texture_modes` 携带与批记录
/// +0x0C 同构；批轨 texenv=record +0x04=1（MODULATE，E-0223 84a 事实③）＝
/// 本层 `tex×color` shader 同形。
/// **池域收口（RENDER-EV-92/93/94 `(d″)` 全闭）**：批槽次级块
/// `CGxStringBatch`（`TAllocatorHashTable<BATCHEDRENDERFONTDESC,HASHKEY_NONE,96>`，
/// 构造期 adjusted vft `0x6f95d4f4`／拆机基形 `0x6f95d4e0`）＋
/// `CDataAllocator.cpp` 具名池家族 `{d150/d1f0/d0f0}`（管理器 `0x6fbba1d0`）＋
/// `.data` 七组 12B `TSExplicitList` 锚带（`0x6fb66554..0x6fb665b0`，桶条目
/// `{+0 link_offset,+4/+8 内嵌哨兵 TSLink}`）＋`STRINGVIEWMATRICES` 全局表
/// `0x6fbbd360`＋顶层关机链 `FUN_6f027700→6f174d50→6f175df0→6f0cf420` 均为
/// 引擎 C++ 内存管理细节，与本层 Rust `Vec` 承载正交（零行为差）。
/// 承载差登记（RENDER-EV-90-C/96-C 精化；①②注记级维持、③档 1/3 落码+档
/// 4/5 与 backdrop BlendAll 沿留）：①引擎槽内 qsort 重排聚批（比较器
/// `FUN_6f0c1470`＝`*a−*b`，键=纹理池句柄）vs 本层 painter 序连续段
/// （`texture_runs` 不重排）——引擎跨纹理 flush 序=句柄升序（运行期堆址序，
/// 静态不可复现）＋槽分配结构=注册链入链站运行期沿留（第 86/87 轮 `(b″)`），
/// 产品单 DrawList 与引擎 50 槽批序无在档映射，任何重排=猜测，维持登记
/// （无重叠/不透明面两序等价；重叠半透跨纹理序差=登记面）；②**UI 投影 z
/// 映射与 `record[0]` bit2 极性勘正（RENDER-EV-95 事实①② 收口，勘正 EV87
/// L461 bit2 极性倒置）**：三条 UI 正交链闭式已全闭（链 1 `FUN_6f175550`
/// `(0,+500)`→`z_depth=z/500`；链 2 `FUN_6f190000` `(-500,+500)`+列 2×−1→
/// `z_ndc=-z/500`，callers 恰 3 含 `CSimpleTop` 槽11 `FUN_6f0b7e50`；链 3
/// 文本 `FUN_6f0d6990`/`6f0e0740` `(-1,+1)`→`z_ndc=+z`；GL 双负相消
/// `6f0f1010`/`6f0f0f30`＋`glDepthRange(0,1)`）；`CSimpleTop` 槽11 覆盖链 1
/// 为链 2 后，槽12 `FUN_6f0c0260` 发射 `z_engine=rec+0x18×(-500.0)`
/// （`[0x6f95ce5c]=-500.0f`）⇒ `z_ndc=+rec+0x18`、`z_depth=(rec+0x18+1)/2`。
/// 按 `e0234:300` 有效态公式 `eff=(1<<b)&~block&0x7f`（`record[0]` 为强制关
/// 掩码）：**常态 2D HUD/菜单**（`[+0x7c]&2==0`）保持 `record[0]=0xf`（强制
/// 关 bit2 ⇒ `eff_bit2=0`）→ **`GL_ALWAYS(0x207)`**（无视缺省 `1.0f→1.0`，
/// 恒绘于 3D 场景之上）⇒ **常态 2D UI 全域与本层无深度缓冲严格等价**；
/// 仅**世界空间 3D 血条/状态条**（`CStatBar`/`CHeroLevelBar` slot31
/// `FUN_6f3b06a0` 写 `[+0x80]` 并置 `or [+0x7c],2`；`CUnitTip` slot28
/// `FUN_6f3b0700` 写 `[+0x80]`〔slot28 槽语义按类族局部化＝非全族共享深度
/// 槽：三表基体 `FUN_6f0bc080`＝lerp 归一化 getter `(cur−min)/(max−min)`、
/// `CSimpleRegion` slot28=`FUN_6f0c0190` 双参非深度域，RENDER-EV-97 事实②〕）
/// 清 bit2 得 `record[0]=0xb`（`eff_bit2=1`）→
/// **`GL_LEQUAL(0x203)`** 与 3D 场景深度缓冲遮挡测试——两段合成 UI 层无场景
/// 深度面＝架构不可达维持登记〔上游到达面 RENDER-EV-97 已甄别＝直呼/FF/2
/// disp8+disp32/FF/4/绝对形四通道普查 39 站容器身份全表零站指向三深度施加
/// 体，静态到达仅剩 CFrame 族 slot31 基体传播站 `0x6f09b8cb` 与
/// `CGameWar3::slot3` 十二槽广播站 `0x6f1c1ec2`（接收者由运行期槽内容决定）
/// ＋GameState 0x80268 事件域注册帧桥；深度 float 注入族＝FDF 构造路径
/// 〔CStatusBar slot60／`FUN_6f0ca1d0` 0.0153f 常量／CChatDialog slot55
/// 偏好 float〕＋运行期到达沿留，EV97 事实①③⑤⑥⑦；**RENDER-EV-99 精化**＝
/// 广播枢纽容器＝**16 元引用计数槽**（ctor `FUN_6f1bab90` `push 0x10/4`＋
/// `[+0x54]=0x10`，三广播体循环界 `cmp esi,0xc`＝12 有效玩家槽；填装体
/// `FUN_6f1ca1e0`＝'ylp+' 键查 `InstanceGenerator<CPlayerWar3>` 对象写槽＋槽序号
/// `[+0x264]`＋team map；`DAT_6fbe4238`＝CGameWar3 单例指针写站恰 4）；
/// `CUnitTip` 专有派发站＝`FUN_6f374e60`（CPreselectUI 单例 `DAT_6fbe6524`，
/// 上游＝`CPreselectUI::Update FUN_6f377fd0` 链；`("SelectionCircle","ScaleFactor")`
/// 偏好尺寸链），`mov reg,[reg+0x70]` 后直呼 7 站全甄别零站指向 CUnitTip＋
/// `0x6f3b0780` 孤儿体；三表 `CTextFrame`/`CListBoxItem`/`CTimerTextFrame`
/// slot31/32 覆写＝`FUN_6f0a9d10`/`6f0a9d30`（体＝基体传播＋`FUN_6f0bd630(+0xb4,0)`）；
/// `FUN_6f0b02e0`＝八站直线 SetFontHandle 广播孤儿体（「七站簇 jumptable 臂」措辞
/// 勘正）〕；③引擎六档
/// HighlightAlphaMode（E-0085⑤ 0..5）经批记录 +0x0C→flush
/// fmt 透传六表（E-0234 表族；直发轨逐片 fmt=BlendAll 布尔 `{false→0,
/// true→2}` 两档化，RENDER-EV-85 事实③——`walk.rs emit_backdrop` 当前传
/// mode 0，承载缺席作为候选登记，见 e0223 消费注记九/十）——本层已落码档 1
/// （ALPHAKEY 同因子对+ref 192/255 discard）/档 3（ADD (SRC_ALPHA, ONE)+
/// α 不贡献覆盖度，见 [`FramePipeline::pipeline_alphakey`]/
/// [`FramePipeline::pipeline_add`]）；档 4/5（MODULATE/MODULATE2X）＝目的
/// 缓冲反馈乘（RGB×dst／2·RGB×dst，E-0234 表对档 4/5）架构不可达（UI 层
/// 目标不含场景）＋语料零声明＝不透明臂沿留登记。
/// 绘制序＝DrawList 序（painter；无深度缓冲）。
pub struct FramePipeline {
    /// 不透明管线（AlphaMode 0=DISABLE——混合/alpha test 双关，E-0234
    /// `eb230` 档 0 面；4/5 承载沿留亦走本臂，见
    /// [`FramePipeline::pipeline_for_mode`]）。
    pipeline: wgpu::RenderPipeline,
    /// BLEND 档 2 管线（AlphaMode 2：RGB `(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`
    /// ＋α 通道覆盖累加 `(ONE, ONE_MINUS_SRC_ALPHA)`（UI-BLEND-A-FIX-W）+
    /// alpha test ref 4/255 discard——E-0234 表对档 2，见
    /// [`SHADER_FS_ALPHA_TEST_TEMPLATE`]）。
    pipeline_blend2: wgpu::RenderPipeline,
    /// ALPHAKEY 档 1 管线（RENDER-EV-90-C）：E-0234 表对档 1=(0x302,0x303)
    /// ＝与档 2 同因子对（blend 态同 [`Self::pipeline_blend2`]）＋alpha
    /// ref 192/255 discard（E-0234 alpha 表档 1——色键阈值，见
    /// [`SHADER_FS_ALPHA_TEST_TEMPLATE`]）；α 通道覆盖累加同 blend2（档 1
    /// RGB 因子=档 2 ⇒ 两段合成 RGB 等价证明同式）。
    pipeline_alphakey: wgpu::RenderPipeline,
    /// ADD 档 3 管线（RENDER-EV-90-C）：E-0234 表对档 3=(0x302,1)=
    /// (SRC_ALPHA, ONE)＝加色（引擎单段 F'=F+src·a）；α 通道 (ZERO, ONE)=
    /// 加色 quad 不贡献覆盖度（引擎 α 无下游消费〔84a 事实⑤〕＝承载自由
    /// 度；与覆盖累加任意交错序 RGB 逐项等价，推导见 [`FramePipeline`]
    /// 头注）。alpha ref 档 3=4＝档 2 同值 ⇒ shader 模块复用 blend2。
    pipeline_add: wgpu::RenderPipeline,
    /// 合成纯色载体档管线（[`SOLID_FILL_BLEND_MODE`]）：同一 blend 着色器，RGB 因子
    /// 同档 2，α 通道＝覆盖累加 `(ONE, ONE_MINUS_SRC_ALPHA)`。
    pipeline_solid_fill: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    sampler_repeat: wgpu::Sampler,
}

impl FramePipeline {
    pub fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        // alpha test 阈值单源：E-0234 alpha 六表（档 1=192/档 2·3=4；
        // `alpha_test_ref_e0234`＝trunc(ref)×0.003921569 引擎公式转录）。
        let ref_alphakey =
            crate::render::device::alpha_test_ref_e0234(1).expect("E-0234 alpha 表档 1 恒域内");
        let ref_blend =
            crate::render::device::alpha_test_ref_e0234(2).expect("E-0234 alpha 表档 2 恒域内");
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader_src(format.is_srgb(), None))),
        });
        let shader_blend = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui-blend"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader_src(
                format.is_srgb(),
                Some(ref_blend),
            ))),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-s2-frameui-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-s2-frameui-pl"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        fn vertex_state(module: &wgpu::ShaderModule) -> wgpu::VertexState<'_> {
            wgpu::VertexState {
                module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 32,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 8,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 16,
                            shader_location: 2,
                        },
                    ],
                })],
            }
        }
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // AlphaMode 0=DISABLE（E-0223⑤）：混合/alpha test 双关
                    // ——E-0234 `eb230` 档 0 双 Disable 面。
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // BLEND 档 2（E-0234 表对档 2 消费）：RGB=glBlendFunc(SRC_ALPHA,
        // ONE_MINUS_SRC_ALPHA)；alpha test ref 4/255 在 shader discard 承载
        // （见 [`SHADER_FS_ALPHA_TEST_TEMPLATE`]）。**α 通道=覆盖累加 `(ONE,
        // ONE_MINUS_SRC_ALPHA)`（UI-BLEND-A-FIX-W 推广，载体档同式）**——
        // 产品两段合成的 RGB 等价充要条件（目标 α＝覆盖度），沿档 2 单式
        // α 自混 `a²+d(1−a)` 时半透纹素渗漏 `a−a²` 场景（E-0223 注记六
        // 框架延伸）。α 因子定性精化（RENDER-EV-84a 事实⑤）：引擎真值=
        // glBlendFunc 非 separate 的 α 自混形（E-0011 导入面，静态闭合）；
        // 本层覆盖累加＝两段合成架构必要承载，非引擎同值承载。
        let blend2 = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let pipeline_blend2 = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-blend2"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_blend),
            fragment: Some(wgpu::FragmentState {
                module: &shader_blend,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: blend2,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // ALPHAKEY 档 1（RENDER-EV-90-C；E-0234 表对档 1=(0x302,0x303)=
        // (SRC_ALPHA, ONE_MINUS_SRC_ALPHA)＝与档 2 同因子对——
        // BLEND_SRC/DST_E0234 档 1 与档 2 全等）：blend 态复用 blend2 同值
        // （Copy）；差面=alpha ref 档 1=192（色键阈值）→ shader discard
        // 阈值 192/255（`ref_alphakey` 单源字面）。α 通道=覆盖累加同
        // blend2（档 1 RGB 因子=档 2 ⇒ 两段合成 RGB 等价证明同式；引擎 α
        // 无下游消费〔84a 事实⑤〕=承载自由度）。
        let shader_alphakey = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui-alphakey"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader_src(
                format.is_srgb(),
                Some(ref_alphakey),
            ))),
        });
        let pipeline_alphakey = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-alphakey"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_alphakey),
            fragment: Some(wgpu::FragmentState {
                module: &shader_alphakey,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: blend2,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // ADD 档 3（RENDER-EV-90-C；E-0234 表对档 3=(0x302,1)=(SRC_ALPHA,
        // ONE)＝加色——引擎单段 F'=F+src·a）：RGB 因子入 UI 层目标累积；
        // α 通道 (ZERO, ONE)=加色 quad 不贡献覆盖度（引擎 α 无下游消费
        // 〔84a 事实⑤〕=承载自由度）——与覆盖累加（blend2）任意交错序
        // RGB 逐项等价：mode2 先 mode3 后＝target=q1·a1+q2·a2、cov=a1、
        // 合成=q1·a1+q2·a2+S(1−a1)＝引擎 F2；mode3 先 mode2 后＝target=
        // q1·a1+q2·a2(1−a1)＝引擎 F2'。alpha ref 档 3=4＝档 2 同值 ⇒
        // shader 模块复用 blend2。
        let add_blend = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let pipeline_add = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-add"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_blend),
            fragment: Some(wgpu::FragmentState {
                module: &shader_blend,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: add_blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // 合成纯色载体档（`SOLID_FILL_BLEND_MODE`，LMCREATE-W）：同一 blend 着色器
        // （alpha test ref 4/255 同），RGB 因子同档 2；α 通道＝覆盖累加
        // `(ONE, ONE_MINUS_SRC_ALPHA)`——产品两段合成（UI 画入透明目标→
        // `quad::with_blend` `(ONE, ONE_MINUS_SRC_ALPHA)` 叠场景）与原版单段 GL 的
        // RGB 结果相等的充要条件＝目标 α 为覆盖度 `1−Π(1−a_k)`；档 2 单式的 α 自混
        // `a²+d(1−a)` 会让半透纯色叠不透明底残留 `a−a²` 场景渗漏、叠空底只剩 `a²`
        // 覆盖度。带纹理 BLEND quad 的同类渗漏已随 UI-BLEND-A-FIX-W 同式推广修闭
        // （mode 2 α 通道同覆盖累加；修前锚=render_direct_e0216 α 自混 191/t6 对照臂
        // 194/92，随锚重制退役）。α 因子定性精化（RENDER-EV-84a 事实⑤）：引擎
        // 真值=glBlendFunc 非 separate 自混形（静态闭合）；覆盖累加＝两段合成
        // 架构必要承载，非引擎同值承载。
        let blend_solid_fill = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let pipeline_solid_fill = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-solid-fill"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_blend),
            fragment: Some(wgpu::FragmentState {
                module: &shader_blend,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: blend_solid_fill,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // 采样契约单源：E-0223⑤ UI 生产端 flags（LINEAR+单层禁 mip+寻址分流）。
        let sampler = device.create_sampler(&ui_sampler_descriptor(false));
        // 平铺位 0xC → 双轴 REPEAT（缺省 CLAMP_TO_EDGE 同上单源）。
        let sampler_repeat = device.create_sampler(&ui_sampler_descriptor(true));
        Self {
            pipeline,
            pipeline_blend2,
            pipeline_alphakey,
            pipeline_add,
            pipeline_solid_fill,
            bind_group_layout,
            sampler,
            sampler_repeat,
        }
    }
}
