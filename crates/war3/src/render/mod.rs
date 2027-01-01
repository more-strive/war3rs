//! S0 渲染切片：winit 窗口 + wgpu surface + present(clear) 空循环演示壳
//! （ADR-0002 §5 切片落点；feature="render" 默认关，构建卫生，S1 翻默认）。
//!
//! 证据链（全部既有 E-ID，零新取证）：
//! - **E-0005/E-0009/E-0032/E-0036**：偏好域真值来源。reswidth/resheight/
//!   colordepth/adapter/refreshrate 为表项 id 0..4（物理序即 id，E-0036 编入表
//!   逐项对真档校验），默认真值 800/600/16/0/75（E-0005 注册表 blob 锚对）。
//!   读值只经 prefs 产品面（[`crate::prefs::RuntimePreferences::read_int`]，
//!   E-0032 `FUN_6f023ed0` 语义），**绝不硬编码**；注册表覆盖真值经
//!   `load_from_registry` + 注入式 [`crate::prefs::RegistryStore`] 回放
//!   （hive/根前缀未证 = E-0036 未决，活注册表后端不冒充）。
//! - **E-0078**：窗口契约语义——标题两支均 `"Warcraft III"`；主窗双分支
//!   （窗口化 EDX=0 vs 全屏 EDX≠0）。
//! - **E-0012**：窗口化支 CreateWindowExA 尺寸 = CW_USEDEFAULT×4（偏好宽高
//!   **不经**窗口化支初始尺寸）→ [`params::WindowPlan::windowed_inner_size`]
//!   为 `None`；全屏支宽高取参数结构 +8/+0xc，显示模式切换 `FUN_6f0e7980`
//!   （逐项比较→ChangeDisplaySettingsExA CDS_FULLSCREEN→SetWindowPos→
//!   ShowWindow(3)）＝显示模式试探序列原型。
//! - **ADR-0002（802bf31 审定）**：审定点① = wgpu/winit 精确版本钉死
//!   （`crates/war3/Cargo.toml` 注记版本与理由，升级走独立刀）；② = S0 验收
//!   「事件流对拍为主面 + 帧哈希仅存在性」（逐位帧哈希自 S1 起）；③ = 无头
//!   确定性走 wgpu 软件适配器（WARP 类）；⑤ = 偏好域注册表真值回放。
//!
//! 分层（决策面全部纯函数、单测覆盖；活壳只做接线）：
//! - [`params`]：偏好真值 → 窗口/surface 参数推导（E-0005 真值回放面）。
//! - [`present`]：present 空循环状态机（(事件,状态)→命令，事件流对拍主面；
//!   帧哈希仅存在性 = 帧号单调，逐位哈希归 E-0107 harness）。
//! - [`adapter`]：适配器选择策略（`DeviceType::Cpu` 软件适配器优先，
//!   ADR-0002 §3；原版「偏好 adapter 选显示适配器」为另一面，真值记录在
//!   [`params::WindowPlan::adapter_pref`]，两者不混淆）。
//! - [`shell`]：活壳接线（winit `ApplicationHandler` + wgpu surface）——
//!   真机开窗无法无头自动化，未决登记见 `docs/evidence/e0131.md`。

pub mod adapter;
// 字形图集 GlyphProvider 实装（E-0224 消费刀·线A；**fontraster 门内**——循
// font::raster 门惯例，依赖 GlyphCache 栅格面；默认档路径 GlyphProvider 仍是
// frameui::NoGlyphs，frameui 既有面零改动）。
#[cfg(feature = "fontraster")]
pub mod atlas;
pub mod device;
// 正式 RenderFrame 数据组合（Terrain→Model→HUD 固定绘制序，单一
// encoder/帧目标；E-0212/E-0216/E-0235/E-0135 既有证据纯组合消费）。
pub mod anima;
// 序列钟（E-0302 落码契约消费：菜单背景模型恒 SEQS[0]／「区间起点＋帧内时间」／
// 循环真模回绕／非循环钳尾停活／首帧 dt=0；菜单台账第 55 轮消费）。
pub mod anima_seqclock;
// 几何集动画可见度消费面（GEOA alpha→帧字节→绘制门：E-0235 刀8 解析+
// E-0276 ②按序列分帧采样+E-0235 ㉗量化+E-0274 ③④绘制门+E-0302 序列时钟
// 契约；菜单台账第 44 轮消费）。
pub mod geoset_anim;
// 菜单路径逐部件层动画表（E-0303 契约 10 KMTF 层纹理翻页轨，2026-11-28 菜单
// M2 写码窗刀①消费：装载期建表＋每帧有效纹理号采样；wgpu 接线在 model3d）。
pub mod layer_anim;
// 粒子发射器 1（PREM）求值域（E-0235 增补 aq..au 消费·w38：更新核
// FUN_6f19c520/发射体 6f19b430/锥端点 6f19ae90/环推进 6f19ad00 体级
// 转录；文件域→对象域映射未证=显式输入承载）。
pub mod particles;
// 粒子发射器 2（PRE2 / CParticleEmitter2 / CPlaneParticleEmitter）模拟与 GPU 渲染
// （E-0322 C1–C5 消费：171B 解码＋8 条 KP2* 轨＋61 词 Storm PRNG＋双段插值＋
// Billboard/XYQuad/Tail 网格与共享深度缓冲渲染；接入主菜单背景模型）。
pub mod particle2;
// 对局世界模型 PRE2 每实体宿主（E-0326 增补二 消费；共享模型模板＋实体 holder）。
pub mod particle2_host;
// 光源节点（LITE）求值带（E-0235 增补 aq..au 消费·w38：daa0 臂世界矩阵
// +KLAV 可见度+c440 量化；灯值→设备施加站未锚=值轨采样仅暴露）。
pub mod model_lights;
// 区域灯计算站（E-0235 增补 bb..bk + W16 事实㊶–㊷ 消费·w40 R2 / W17-W：
// CGxuLight 容器 6f0cb500/6f0cb5a0/6f0cc190 + cc650 8 槽选灯补零与格缓存短路 + 6f73a830 块中心提交）。
pub mod scene_lights;
// RIBB 丝带发射/绘制核（E-0235 增补·W16 事实㊸ 消费·W17-W：0x164 POD 对象配置 19b0e0 /
// 逐帧 19c520 / 四角发射 19ae90 / 条带绘制 19bc20 / 场景入口 1396d0，接渲染树第 3 类 pass）。
pub mod ribbon;
// 闪电条带提交侧骨架（E-0313 增补 FHRES-EV §B×FHSTRIP-EV §B 消费·2026-12-10
// SPLAT-STRIP-W 第 58 轮：管理器壳 FUN_6f87b100 逆序遍历＋每记录提交体回调分派/
// 脏位回置/门观测/恒等基装卸＋有序 25 站 trace；迷宫与绘制语义缺席登记）。
pub mod lightning_strip;
// 菜单模型批光照＋雾（E-0304 增补四契约 v4 消费·2026-11-29 写码窗：引擎灯值域＋选灯
// 稳态 min(上限,候选)＋逐顶点灯项（RGB 与 alpha 两路）＋场景雾 CFog／UI\MiscData.txt 读法
// ＋片元合成纯函数；wgpu 接线在 model3d，菜单背景渲染器专用）。
pub mod model_shading;
// 相机视图/投影矩阵组装链（E-0254+E-0249 面③ 消费·P2 线D D1：compose_3x4/
// GL 双装载体逐项转录+域→基工程承载+每帧读点映射；写入体未逐=未决①③ 沿留）。
pub mod camview;
// 实体→模型渲染生命周期（E-0235 消费·实体渲染刀：EntityId 绑定→动画快照
// →销毁释放，三失败面结构化；2026-11-16 渲染链接线收口刀晋升入 lib——
// 前形态=tests #[path] 双编译，见 plan-entity-render-20261116.md 尾）。
pub mod entity_render;

/// 选圈呈现生命周期（E-0264 面① 消费，2026-11-18）——生命周期
/// FUN_6f637360×形状锚 Profile 键×E-0262 选择域差分；半径源=推断级
/// 未决②与档值面未决⑨=显式输入边界。
pub mod selection_circle;

/// 队色总装体（E-0264 面③ 消费，2026-11-18）——FUN_6f335e90 三数组
/// 16 全谱+`%s%02u` 拼名+装载分流+三关系色域；顶点色施加未决③/玩家→
/// 索引站未决④=呈现侧另刀。
pub mod team_colors;

/// 单位影子域（E-0264 面④ 消费，2026-11-18）——unitshadows 偏好=渲染
/// ctx+0x970 位 0x100 双支+影态 unit+0x25c 哨兵族+复位域表；叠层贴印
/// 几何=render 装载域另刀。
pub mod unit_shadow;

/// tile 地面 pass 纯色 cell 系统（E-0268 面② 消费，2026-11-18）——
/// **cell 地面 pass=纯色定谳**（tile BLP 不经此 pass）；0x94B cell 记录
/// +装配体+逐层五对门发射；设备带=journal 承载。
pub mod ground_pass;

/// 设备带三站（E-0268 面③ 消费，2026-11-18）——视口/深度域/裁剪盒站
/// （参数序 x1,x2,y1,y2,near,far 归一化+像素化双轴）×帧清体（glClear
/// 0x4100 无 stencil+清色兜底 0xffff0000）×UI 正交（far=500.0）。
pub mod viewport_station;

/// PTYP=2 顶点变换站（E-0268 面① 消费，2026-11-18）——快速支四门+
/// 通用支 case1..5 流布局+ctx+0x224==1 调色板软变换（E-0265 消费侧
/// 闭合：M×0x30 条目 3×4 积，软浮点乘加）。
pub mod vstream_station;

/// 世界坐标关系面（E-0268 面④ 消费，2026-11-18）——E-0212 刀15 行/列
/// 映射闭合（行主序 行×(W+1)+列/1/128 格倒数/越界哨兵）×原点公式
/// （−98304+(h14|0x22c000)<<9−6144）×近角门与 z 差 ≥2^-23 回写阈×
/// 18 值循环域装配体。
pub mod world_coords;
// 实体→模型绑定解析层（E-0229×E-0235 消费·实体模型绑定刀：显式语料模型 vs
// 实体驱动未证两分、放置变换接入、未证面显式挂账；纯数据零行为）。
pub mod entity_binding;
// 实体→模型资源解析源·destructable 域（E-0249 面① 消费·2026-11-18 场景实体
// 驱动链刀：<file><N>.mdx 变体语料机制+死态/随机域结构化拒绝）。
pub mod entity_model_source;
// 世界场景实体集合与更新接口（E-0249×E-0229×E-0253 消费·2026-11-18 场景
// 实体驱动链刀：prelude doo 面+脚本单位面→呈现侧物化+差分更新）。
pub mod frame3d;
// 0xa0 叠层帧带（E-0268 增补 A/B 消费·SPLAT-W2：分派臂 case→类号映射＋帧层
// 21 站发射序＋SplatFrame 只读站清单；走查器=帧前更新调用方侧）。
pub mod frame_splat;
// 0xa0 叠层槽→绘制提交记录（E-0300 增补（SPLAT-EV）F/G＋增补十 A/B＋增补十五 D.1 勘误消费·
// SPLAT-W3/W4/W5：全七站提交数据与已核证设备态）。
pub mod splat_draw;
// 0xa0 叠层 GPU 栅格化 pass（E-0300 增补十五 SPLAT-EV2 §C/§E 契约 S-EV2-3 消费·SPLAT-W5：
// 36B 顶点流＋BGRA→RGBA 洗牌＋ClampToEdge/mip＋GL_MODULATE＋class 4 场景灯＋硬件 GL_FOG＋
// alpha discard 0x3c808081＋全类 DepthMask OFF）。
pub mod splat_pass;
// CTerrainUberSplats 管理器与站 19 纯色刷（E-0300 增补十五 SPLAT-EV2 §A/§E 契约 S-EV2-1 消费·
// SPLAT-W5：1/256s 状态机帧推进与渲染站 19 逆序零脏位纯色刷分治＋Finish/Reset/Destroy）。
pub mod ubersplat_mgr;
// 世界血条发射体系＝CSimpleStatusBar（简单帧克隆）纯核（E-0264 增补五 HEALTHBAR-EV §D 契约
// V1–V7 消费·HPBAR-W：类域表/SetMinMaxValue 双钳/GetRatio＋attach 序＋谓词门序全序＋安装体
// 七参注册形＋防抖 0xd0006 广播＋池增容/按名克隆＋活动总表键形；屏上发射不造帧）。
pub mod healthbar;
pub mod world_scene;
// 对局帧装配面（真实地图首帧：地形层+已证模型层 CPU 装配+GPU 就绪件；
// 2026-11-16 渲染链窗——E-0212/E-0235 既有证据装配消费，缺省模型=显式
// 声明已证语料档，实体级驱动=U-ER-1 未证沿留）。
pub mod frameui;
pub mod game_frame;
pub mod gpu_ui;
pub mod model3d;
pub mod params;
// E-0274 消费刀：段化索引提交/逐趟色算/双队列排序/批可合判/菜单入口链
// （消费端形状纯数据零 wgpu；写方=未决①②归求值域接口不越界）。
pub mod drawpass;
pub mod present;
pub mod quad;
pub mod shell;
pub mod window_gfx;
// w3e → 地形绘制输入（E-0212 刀15 消费；纯数据零 wgpu，与 GPU UI 分离——
// 纹理/层级/裁剪/相机链路未证，顶点只承载证据闭合字段）。
pub mod terrain;
// tileset → 地块纹理装配（原版 Terrain.slk 字段解析 + BLP 上传载荷；
// 缺档/坏档/未证像素形态逐槽结构化，不静默白垫）。
pub mod terrain_art;
// w3e → 地形绘制输入·GPU 执行面（E-0212 刀15 消费；wgpu 绘制输入+离屏
// WARP 字节级验证——诊断编码=验证面非地形视觉，纹理/相机/光照未证不占位）。
pub mod terrain_gpu;
pub mod terrain_mesh;
// E-0252 地形混合域原语面（P2 线D D2 消费：桶判别全尸转录/纯色桶纹理表/
// 角点纹理下标重映射环/默认采样 flags 公式/四角法线族+ε 回写门/PTYP 顶点
// 格式；R-G1..G5 沿留=设备绑定站与角点法线生成公式未逐）。
pub mod terrain_blend;
// 装载尾部角点法线刷新环（E-0298 六期 T/七期 V 消费：FUN_6f71f570 公式
// asm 全钉转录+装载形态原点常量承载——法线真值域=编辑期，装载期退化形
// 如实；R3′-asm 公式消费刀）。
pub mod terrain_normal;
// TerrainGpu 纹理/层混合扩展：数组纹理采样 + level_nibble 层筛选 +
// E-0234 设备混合档映射（原版地形混合公式未证，层→档由调用方声明）。
pub mod terrain_textured;
pub mod terrain_water_gpu;
// 覆盖层 GPU 通道：模型带覆盖层几何+逐桶纹理绘制（E-0252 装配面+
// E-0282 R1′ 收口消费——C2 首刀）。
pub mod terrain_overlay;
// Terrain geoset 数据层：地面 tile 纹理游程带（E-0300 增补三 J/K/L 消费——
// 逐格分层/CellInfo/qsort/游程条目/槽顶点流+UV+索引/发射清单+CPU 光栅 oracle；
// 未闭合输入=显式入参，Unsupported 注册表见 GEOSET_UNSUPPORTED）。
pub mod terrain_geoset;
// 地形线框索引转换（ConvPath）、瘟疫内联叠加层（InlineEntryBand）与纹理尺寸变体旗
// （TileVariantFlagSource）（E-0300 增补十四 D 消费·w44⑱ W19-W；销案 GEOSET_UNSUPPORTED 8→5）。
pub mod terrain_blight_conv;
// Terrain geoset 数据源装配：w3e 装载形态→CornerGrid（E-0300 增补三 J2+
// 增补四 P 消费——位置=FUN_6f740ac0 式、法线=FUN_6f73cd30 刷新环〔第①轮
// 逐角坐标重写〕、tile 字节=装载钳制+终段 0xe0 支；cliff/water 重建支=
// 注册表沿留）。
pub mod terrain_cliff_types;
pub mod terrain_geoset_source;
// Terrain geoset GPU 绘制带：批发射顶点流+逐条目纹理绑定+FUN_6f705090 直绘形
// （conv=0/mode 3=GL_TRIANGLES）；fmt→E-0234 混合档由调用方显式声明。
pub mod terrain_geoset_gpu;
// Terrain 模型装载链：cliff 过渡/水面斜坡模型的拼名・变体探测・格枚举・池与装载仲裁
// （E-0300 增补二 H/三 J8/四 L/五 R·S/六 O·Q/七 T × E-0235 对账消费；w44④）。
pub mod terrain_model_load;
// CliffModel 装配体：MDX 解析产物→节点三流/绘制组/纹理槽（FUN_6f749c10 asm w44e）
// +纹理槽替换 FUN_6f748380（w44④）。
pub mod terrain_cliff_model;
// CliffModel 条目的放置・变换・吸附（E-0300 增补八 E 节 1–7 消费：矩阵原语 FUN_6f1ad5f0/
// 6f1ab770/6f1ade60/6f1ad590/6f1ab630、放置体 FUN_6f742080/6f73f610、吸附 FUN_6f714650/
// 6f714520/6f72c2f0、重放置 bit0 支；类型纹理 FUN_6f725bc0；w44⑥）。
pub mod terrain_cliff_band;
// cliff 带/阴影投影带的绘制形：设备调用边界上的发射序（FUN_6f736c20 cliff 纹理面/
// FUN_6f737500 阴影投影节点段＋设备调用流；不入呈现——设备层调用边界见 terrain_cliff_device；w44⑥／w44⑧）。
pub mod terrain_cliff_draw;
// 设备层调用边界（CliffDevicePath；E-0300 增补九 F 节 4 消费：格式 (0,2)/(0,3)、mode→GL
// 枚举表、置空规则、虚槽级事件骨架、类型纹理旗标位命名与缺省纯色桶色；w44⑧）。
pub mod terrain_cliff_device;
// 阴影投影 pass 数据面（增补九 F 节 2／3：块级 quad 源 FUN_6f740ac0／FUN_6f718400、投影 pass
// 编排与回退门、脏位分派表、重放置 bit0 支全序；呈现阻塞＝设备状态未取证；w44⑧）。
pub mod terrain_cliff_shadow;
// GL 设备态机位：六位差量门（effective=base&~record&bit）+投影/回退 GL 站
// （E-0300 增补十 A/B/C 消费·2026-12-01 W11 写码窗：混合表/alpha 表/类号表逐值是
// 真字节读数；呈现阻塞证据级解除，帧像素仍归 J6 他机）。
pub mod terrain_cliff_glstate;
// 0xa0 回退对象注册表（ctor/dtor/克隆追加/生成/移除/全标）与回退绘制调用流
// （E-0300 增补十 B/E 消费：类号表选态+FUN_6f737310 常量色/逐顶点色分支）。
pub mod terrain_cliff_fallback;
// 地形 splat 条带帧宿主两站与视域矩形五体链（E-0300 增补十六/十七/十八×勘误裁定
// 消费·2026-12-10 SPLAT-W5b 写码窗：FUN_6f368480 两站 dt_world/dt_idle＋块可见面＋
// 形变容器三面；bit2 只按空集形态）。
pub mod splat_host;
// FogOfWar 配色与四表 LUT（增补九 B3／B4／B8：色源 UI\MiscData.txt、渐变式、32bpp／16bpp；w44⑧）。
pub mod terrain_fog_lut;
// 阴影掩码贴图子系统数据面（ShadowTexture：记录／创建／填充／标脏／GL 上传参数；呈现阻塞；w44⑧）。
pub mod terrain_fog_mask;
// 悬崖阴影投影呈现链（E-0300 增补九/十/十一/二十三～四十消费·2026-12-26）：块级投影计划
// （FUN_6f737500 数据面）、掩码源 Pending/显式、投影 GPU 验证链、接缝逐点审计与三态审计字段。
pub mod terrain_shadow_projection;
// 地形块 z 界、AABB 与包围球（FUN_6f71f370/6f726430/6f726500；E-0300 增补十一 F.1 消费·W13）。
pub mod terrain_block_bounds;
mod terrain_block_lighting;
mod clip_volume;
// 水层表装载映射（Water.slk → WaterLevelInfo；FUN_6f6c6130/6f743ec0/6f743420；E-0300 增补十一 F.4 消费·W13）。
pub mod terrain_water_table;
// 水体每块网格几何、深度色 256 项 LUT、帧动画步进、岸波门与绘制提交全链（E-0300 增补十二 A–D 消费·W15；销案 LayerRingBand）。
pub mod terrain_water_geom;
// OsTcp 连接构造分派双宿主域转录模型（FUN_6f15aac0/FUN_6f15af90/FUN_6f166ba0 三体
// thiscall 原语逐句；E-0291 注记五十九消费·2026-12-20 RENDER-OSTCPHOST-W；vt 域词/
// IOCP 接线/容器三站上游＝UNPROVEN Pending 承载）。
pub mod ostcp_host;
pub mod texture;

pub use adapter::select_adapter_index;
pub use anima::{skin_vertex, Skeleton, Xform, IDENTITY};
pub use anima_seqclock::{SeqClock, SeqSample, SequenceSpan};
#[cfg(feature = "fontraster")]
pub use atlas::{
    emit_screen_text_quads, emit_screen_text_quads_with_state,
    emit_screen_text_quads_with_state_xy, frame_rect_px, frame_rect_px_xy,
    owned_text_extent_measurer, scale_tracked_text_extent_measurer,
    scale_tracked_text_extent_measurer_xy, text_extent_of, text_extent_of_xy, AtlasGlyphProvider,
    ScreenTextEmit, TEXT_WRAP_SLACK_PX,
};
pub use camview::{
    compose_3x4, compose_3x4_val, modelview_4x4, mul_4x4, projection_4x4, GL_MODE_MODELVIEW,
    GL_MODE_PROJECTION, GL_MODE_TEXTURE, IDENTITY_BASIS, PROJECTION_ZSCALE_BITS,
};
pub use entity_binding::{
    first_loop_sequence, BindingEvidence, EvidenceState, ModelBindingPlan, ModelBindingTable,
    ModelResolution, ModelSource, ModelTransform, SequenceBinding, UER1_MODEL_PATH_REASON,
};
pub use entity_render::{
    BindError, BindReport, BindingAudit, EntityPartSnapshot, EntityRenderRegistry,
    EntityRenderSnapshot, EntitySnapshotStats, ModelResource, PartTexture,
};
pub use frame3d::{
    Frame3d, Frame3dError, FrameLayer, FrameOutcome, ModelSlot, RenderFrame, TerrainLayer,
};
pub use frame_splat::{
    SplatFrame, SplatStation, SplatSubmission, StationEmission, DISPATCH_FALLBACK_ARMS,
    FRAME_STATION_ORDER, LAYER_MARKER_CLASS2, LAYER_MARKER_CLASS3, LAYER_SELECTION_CLASS1,
    LAYER_SHADOW_FALLBACK_SUB1, LAYER_SHADOW_FALLBACK_SUB2_WATER, LAYER_SINGLE_SLOT,
    LAYER_UBERSPLAT_CLASS4,
};
pub use frameui::{
    assemble_quad_geometry, assemble_quad_geometry_into, backdrop_background,
    backdrop_border_pieces, control_backdrop, control_mouse_over_highlight,
    control_state_backdrop4, edge_file_band, emit_open_popup_overlay_after_text,
    emit_open_popup_overlay_after_text_xy, flip_uv_gate, glyph_advance_e0224, glyph_cache_key,
    glyph_quad_from_slot_e0224, glyph_quad_indices_e0224, glyph_uv_e0224,
    highlight_alpha_file, highlight_alpha_mode,
    layout_px_rect_with_content, layout_px_rect_with_content_xy, layout_px_rects,
    layout_px_rects_with_widgets, layout_px_rects_with_widgets_xy, layout_px_rects_xy,
    modulated_white_color, run_texture_indices, run_texture_indices_into, split_file_band,
    text_markup_quads, text_markup_quads_e0224, text_markup_quads_e0224_sized, texture_runs,
    texture_runs_into, walk_screen, walk_screen_with_control_state_xy, walk_screen_with_state,
    walk_screen_with_widgets, walk_screen_with_widgets_xy, BackdropFace, BorderPiece,
    BorderPieceQuad, DrawList, DrawQuad,
    FramePipeline, FrameRenderError, GlyphEmitSlot, GlyphProvider, MapInfoIconOverlay,
    MapListRowOverlay, MapMinimapOverlay, NoGlyphs, OpenPopupOverlay, RuntimeText, RuntimeTextMap,
    TextureRun, WidgetRenderOverlay, BORDER_PIECE_ORDER, GLYPH_QUAD_INDEX_TEMPLATE_E0224,
    LAYER_BACKDROP_Z, MAX_QUADS_PER_BATCH, SLOT9_FLIP_U_BIT, SLOT9_FLIP_V_BIT,
    SLOT9_GUARD_EXTRA_MASK, SLOT9_GUARD_VISIBLE_MASK, SOLID_WHITE_TEX_KEY,
};
pub use geoset_anim::{
    quantize_byte, visibility_byte, GeosetAlpha, GeosetAlphaTable, FRAME_BYTE_DEFAULT,
};
pub use gpu_ui::GpuUiRenderer;
pub use layer_anim::LayerAnimTable;
pub use model3d::{
    bg_camera_mvp_e0295, look_at_d3d_z_up, look_at_z_up, mat_mul, menu_effective_state,
    ndc_z_unit_range, ortho_e0233, perspective, perspective_e0295, DepthCompare, Model3dRenderer,
    ModelMesh, PartDepthState, SceneCamera, TexturePayload, LAYER_DEFAULT_HOST_RECT_E0295,
};
pub use params::{
    clamp_surface_extent, derive_present_mode, derive_surface_config, derive_window_plan,
    read_display_truth, DisplayTruth, WindowMode, WindowPlan, PREF_ID_ADAPTER, PREF_ID_COLORDEPTH,
    PREF_ID_REFRESH, PREF_ID_RESHEIGHT, PREF_ID_RESWIDTH, WINDOW_TITLE,
};
pub use present::{LoopCommand, LoopEvent, PresentLoop};
pub use quad::{
    upload_rgba8_mips, write_rgba8_mips, BlitError, BlitPipeline, QUAD_INDICES, QUAD_VERTICES,
};
pub use shell::{
    run, run_with_mode, run_with_mode_budget, run_with_mode_budget_and_content, ContentHook,
    RunBudget, RunSummary, ShellError, CLEAR_COLOR,
};
pub use splat_draw::{
    SplatColorBand, SplatColorInputs, SplatDeviceState, SplatDraw, SplatDrawSkip, SplatDrawSummary,
    SplatSkipReason,
};
pub use splat_pass::{
    bgra_dword_to_rgba_bytes, compose_splat_fragment, pack_splat_vertices,
    splat_sampler_descriptor, splat_texture_cache_flags_match, splat_texture_flags,
    splat_texture_path, GlFogCall, GlFogState, GlFogSync, SplatGpuInputs, SplatGpuPass,
    SplatPassError, SPLAT_ALPHA_REF, SPLAT_ALPHA_REF_BITS, SPLAT_VERTEX_STRIDE, TERRAIN_ZFOG_LOCAL,
};
pub use texture::{
    bgra_to_rgba, mip_level_cap, rgba8_payload, sampler_descriptor, sampler_semantics,
    ui_texture_flags, FilterChoice, SamplerSemantics, UploadError, WrapChoice,
    UI_TEXTURE_FLAGS_BASE, UI_TEXTURE_FLAGS_TILE_BITS,
};
pub use ubersplat_mgr::{
    CTerrainUberSplats, UberSplatCreateParams, UberSplatRecord, UberSplatState,
};

// wgpu 类型经本模块再导出，测试/上层只依赖 war3 门面（feature=render 关闭时整体编译出局）。
pub use wgpu::{
    AdapterInfo, Backend, CompositeAlphaMode, DeviceType, PresentMode, SurfaceColorSpace,
    SurfaceConfiguration, TextureFormat, TextureUsages,
};
// S1 起：无头验证路径（设备/队列建立）需要 wgpu/pollster 的更宽类型面，
// 整 crate 再导出（`war3::render::wgpu`），上游依赖面仍只挂 war3。
pub use pollster;
pub use wgpu;

/// 无头/呈现通用 wgpu Instance 单一源（E-0107 适配器归因链环境级修复，
/// 2026-11-16 编排窗裁决落地）：dx12 shader 编译器显式钉 [`wgpu::Dx12Compiler::Fxc`]。
///
/// 归因（e0107.md:106 实证）：`Dx12Compiler::Auto` 在 PATH 含 Windows Kits
/// 旧版 `dxcompiler.dll` 的机器上 LoadLibrary 成功但 `DxcCreateInstance`
/// E_NOINTERFACE → dx12 后端整体 InstanceError → **WARP（仅 DX12 有）不可
/// 枚举**——全量门禁随 PATH 漂移红绿不定（「PATH 剥 Windows Kits」配方即
/// 手工等效 FXC 兜底）。FXC 无外部 dll 依赖，且库内全部 WARP 帧哈希锚
/// 均按 FXC 路径（配方）钉值——显式钉死后各机不再依赖 PATH 状态，锚值
/// 不变。display=None 形与 `new_without_display_handle()` 同域。
pub fn headless_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        backend_options: wgpu::BackendOptions {
            dx12: wgpu::Dx12BackendOptions {
                shader_compiler: wgpu::Dx12Compiler::Fxc,
                ..wgpu::Dx12BackendOptions::default()
            },
            ..wgpu::BackendOptions::default()
        },
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    })
}
