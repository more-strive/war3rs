# 装饰变体颜色与场景光影

## 目标与范围

承接地图场景的对象材质工作。核实原版装饰颜色选取并接入现有场景材质。核实地形和建筑光照、投影的原版输入及呈现入口。沿用本轮已有对象颜色和模型绑定改动。

## 证据和验收

- E-0281「装饰放置变体取色」与 E-0229 W-1/X-1。取证阶段只读基准 Game.dll、安装档和地图分件。Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`。共用 REA 桥冷，未更改队列。
- DotA v6.83d 的 D009 放置变体 0/1/2 对应 RGB (255,255,255) ×7，(0,255,0) ×6，(0,0,255) ×4。其变体 3 的颜色是 (255,0,0)，以表级输入验收。D00B 227 条仍为 (60,60,60)。合成记录验证原版表按变体覆写、派生继承、同通道后覆盖、标准列缺值返回零。有效颜色的白色值走现有未调制材质键。
- E-0212 地图加载调用链、E-0298 静态影与边界位、E-0300 掩码生产与投影设备态、E-0264 建筑/单位影印、E-0313 光照模型生命周期。光影待补的消费条件见后文。

## 地形影网格装载契约

- E-0298 静态装载复核见 `evidence/summaries/e0300-e0313-light-shadow.txt`。成功时将等长 `war3map.shd` 的非零字节编码为 0x61，再根据 W3E 角旗安装边界位。影档缺失、读取失败或错长时，网格保持全零。验收含非 255 的非零值、边界在地图顶角的裁剪、带边界影值及错长/缺档。静态影按格宽、格高各乘 4 建行主序网格。
- 公共代码查到 `render::terrain::engine_rec3_flags`、`render::terrain_fog_lut::CORNER_BOUNDARY_MASK` 与 `render::terrain_fog_mask::fill_mask`。前两者分别提供角旗及边界位判定。静态装载所得字节是填充链的全局输入。活动窗、合成与色表仍需另接帧驱动。
- 真档入口验收在 DotA 正式 Play 装配。128×128 格、512×512 样点、静态位总数 21792，源档哈希见证据摘要。

## 光影未决

- 地形投影尚需确认活动窗的输入并接入合帧。地图装载 `6f76eb21` 置地形位 9，Play 需提供活动视野、共享玩家掩码和高度门。E-0259 R-F1 的 `sight/nsight → unit+0x10c` 仍缺写边。E-0268 case1 在 UberSplat（层 19）之后、普通影回退（层 3）和水面（层 14）之前。当前 `frame3d/encode.rs` 的地形水面和 splat 分在模型绘制的前后，消费需一同处理提交顺序与深度态。
- 投影 GPU 中原始块及节点索引为 u16，全局顶点索引扩大为 u32，保留原局部索引值语义并为条带配置相同的索引格式。验收用不可见的前批顶点将实际三角形推到顶点 65,536，再检查其离屏像素。
- 两个窗轴按填充体 `6f7272c2..330b` 与合成体 `6f71e6db..72c` 对齐。`+0x258/+0x260` 对应地形行，`+0x25c/+0x264` 对应列。原证据羽化段所称的「列主序」沿第一矩形轴命名。转为 `MapShadowPixels` 坐标后，A、V、B 均沿 x 连续，羽化先混合相邻两行，再混合相邻两列。输入显式提供已插值的 V。验收对非方窗、非零原点验证饱和加、边界顺序及 `fill_mask` 取样。
- 建筑影已验证 DotA 的 UnitUI 行、BLP 与 `buildingShadow` 到外观节点 `+0x50` 的连接。正式贴印依赖活旗 `bit16 && (!bit7 || bit27) && (!live_Aroo || bit27)`。E-0340 的 `isbldg +0x3ec` 到单位类型节点 `+0xb4` 的写方、活能力 Aroo 以及移动时旧影撤除顺序仍需闭合。普通单位影复核了 `render/unit_shadow.rs` 与 `world_runtime/fx_env/image_splat.rs`，其 splat 走独立记录。
- 地形、建筑昼夜光已定位两个真实 DNC 资源及原版选灯站。时间到序列相位端点及两槽灯的作用范围仍待核实。

## 建筑结构影写网格契约

- E-0046 与 E-0213 R407 确认 `6f6f0640` 返回 BGRA。E-0264 的 `6f72f200` 按逆行顺序查红道非零的最后一项作为锚，按 alpha `>0x80` 生成掩码。验收用红蓝不同、多个非零红道和 alpha 恰好为 128/129 的非方形图。
- `6f713920` 对两轴做世界位置换算和向零截断，减锚后裁剪、翻行贴印。显示或清除更改 bits 1–3 的计数，超出 0–7 保留旧值，高位与地图静态影共用编码。复用 `math::cvtt::cvttss2si_i32`、`render::terrain_fog_mask::MapShadowPixels`，交付图内半开像素矩形，空交集交付 `None`。实例生命周期和 `6f72fa40` 脏矩形调度留给正式帧接线。
- 验收在带静态影和边界位的样点上交叠贴印，断言计数上限、撤除后恢复原网格、负小数截断、越图裁剪及空交集。
- E-0046 `6f6f0260` 调 `6f7bf920(2,0,…)` 显式要求 BGRA8888。E-0057 case 2 用调色板 BGR 和独立 8 位 alpha 平面，alpha 深度为 0 时输出 255。复用 `blp::decode_palette_mip` 的头、mip 门、调色板和索引分段。按文件 tag 的通用上传路径维持原输出。验收用 alpha 128/129 对比并复核原版三张影图的样点数 24/46/57。
- E-0264 `6f713b20` 拼结构影前缀，E-0046 `6f6f0640` 去末段扩展名并依次尝试 `.tga` 和 `.blp`，读取或解码失败继续。复用 `splat_pass::SHADOW_TEX_PREFIX`、`terrain_model_load::{strip_extension, ModelSource}`、`tga::decode_engine` 和本刀的 `StructureShadow::from_blp`。验收用带点目录和现有扩展名、有效 TGA、无效 TGA 与有效 BLP、两档都失败，另从该入口重跑三张真档影图。

## 昼夜灯动画值写入契约

- E-0313 `6f77efe0` 成功采样后按 BGR 轨道顺序写色字节，按 E-0304 的设备通道换回 RGB。每分量先钳到 [0,1]，再调用 `model_lights::visibility_quantize`。`6f77f250` 未采样时保留灯原强度，最后将负值置零。`6f77f1d0` 以清除平移的节点矩阵变换 `(0,0,-1)`。复用 `LightBandEntry` 的轨样及 `anima::palette_transform_normal`，写入 E-0304 `EngineLight`，菜单 `ShadeLight` 路径维持既有行为。
- 验收使用不同的 BGR 分量与 0.5 量化边界，配合非零矩阵平移、方向基列及缺失/空强度轨。另验证禁用门保留原灯值，保留有效前帧值且负强度归零。字段写入契约见 E-0313，构建帧驱动仍需相位端点和两槽的生效范围。

## 活动视野样点与投影块验收契约

- E-0300 `6f740500` 从当前视野强度格得到样点。每角四邻格均值向下截断，样点按 1/4 间距从角起步，插值结果只在最后再截断一次。复用 `MapShadowPixels::compose_window` 的饱和与边界羽化和 `fill_mask` 的 LUT。验收使用 `active-edge.txt` 和 `active-interior.txt` 中各 256 个原版输出字节。另断言宽高、窗口越界、样点步长与跨块边缘取数。Play 默认 64×64 的 `FogOfWarGrid` 与地图格域未通，且单位视野写入仍缺，不能用当前格面声明正式帧视野。
- E-0300 增补九 B.9 的投影几何覆盖所有有槽可见块。复用 `block_grid`、`block_quad_positions`、`block_slot_uv` 与 `MaskSet`。验收用 8×4 格的两块网格，夹一块 cliff 记录，断言普通块 96 个索引，cliff 块保留附着节点。现有 `build_shadow_projection_plan` 的带内审计继续固定 387 块及 1024 条掩码记录。
- E-0300 的脏掩码上传覆盖整张 16×16 纹理。GPU 更新按 `ShadowMaskBlock::block` 查已分配的掩码记录，复用 `render::quad::write_rgba8_mips` 与初装尺寸门。多个绘制块引用同一记录时共享纹理。验收用不同于绘制块序号的记录号重传，检查可见像素换色，并检查不存在的记录或短缓冲会被拒绝。

## 实现与验证

- 正式 Play 已按每个装饰放置变体提交有效颜色，并随地图装载全局静态影网格。建筑影图装载和计数、地形活动样点合成和掩码重传、昼夜灯轨更新分别有定向入口。帧接线待上节证据闭合。
- `cargo test -p war3 --lib render:: -- --nocapture` 202 通过，含昼夜灯写入、真 BLP 回退及结构影网格计数。全量未跑（多窗口令）。
- 集成回归 `render_terrain_shadow_projection_e0300` 5/5、`render_frame3d` 15/15、`world_scene_e0249` 6/6、`menu_shading_e0304` 10/10、`evidence_index_format` 6/6。投影含软件 GPU 像素回读，分别验证 u32 索引和重传。
- `WAR3_REQUIRE_DOTA_CORPUS=1` 下 `world_build::tests::dota_menu_play_submits_twelve_taverns_to_the_scene` 1/1，确认正式入口的地形影网格、D009 与 D00B 提交。`cargo check -p war3 --lib --bin game_client` 退出 0，有既有警告。

## 正式 Play 昼夜相位与地表灯契约

- 目标为已完成脚本槽装载的普通对局地表层。E-0313、E-0302、E-0332 的显式时间链、E-0300 和 E-0304 的地表材质链已复核 Game.dll 与 War3.exe 基准哈希。重跑转录两次输出一致，证据见 `evidence/summaries/e0313-dnc-terrain-frame.txt`。零 REA job、启动或 attach。
- 同一帧读取脚本的 T 及两个槽。按安装档 `Units\MiscData.txt` 的 `ScaledAnimTime/DayHours` 计算秒值，用 `cvttss2si_i32`、`SequenceSpan::from_sequence` 与 `wrap_core` 复用原版截断和回绕。按模型槽装载计数处理重发，地图资源优先。复用 `world_display_sequence` 的 Stand 标签匹配、`model::parse`、`anima::sampler` 与 `LightBandEntry::update_engine_light`。两档共用相位输入，模型和灯值独立。GLBS 保持初始钟。
- 正式地表取组 1，顶点用块中心选择的 8 灯与白材质，后做纹理调制和 RGB 雾。复用 E-0304 灯算式、`terrain_block_bounds::block_sphere` 和 UberSplat 的 GPU 灯记录。验收断言 Felwood 两槽的 0h/6.25h/12h/24h 相位，真实键经量化后的颜色区别，重发后只重载对应槽。GPU 用白色贴图、向上法线、已知环境/漫反射灯和非白样点检验逐通道灯值。
- 未决仍包括组 3 状态的产品映射、模型三队列写方、建筑投影活门与当前活动视野。W3 几何片元与正式帧属于本刀，水、模型和投影消费以各自契约闭合为前置。

### 地表帧实现与回归

- 窗口与离屏入口读取脚本推进后的两槽。地表与悬崖顶点消费地形灯组；块球心复用 `terrain_block_bounds::{block_z_bounds, block_sphere}`，水高来自水体桥面同一 `Water.slk` 第 0 层。点灯逐块限 8，纯方向灯并用单记录。GPU 刷新取 E-0304 的 `select_lights_e0304`、UberSplat 与地表共用 `model_shading::gpu` 灯记录和 WGSL，沿用 `SCENE_FOG_WGSL`。没有已装载 DNC 灯组时沿用无灯路径。产品强制组 3 仍未接线。
- 实际回归记录：`cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）；`render_terrain_geoset_e0300` 13/13（WARP 像素含定向灯、两块点灯择一及清除）；`render_splat_gpu_e0300` 5/5、`menu_shading_e0304` 10/10。要求真语料的 DotA Play 用例 1/1，保留原颜色、影网格与酒馆锚并验证 Felwood 两槽的 0/6.25/12/24 点变化、环境强度 0.25/0.4、同路径单槽重发。全量未跑（多窗口令）。
- 证据索引定向格式回归 6/6。

## 正式 Play 的 CUnit 模型照明契约

- E-0313 已核对 Game.dll、War3.exe 基准哈希。`6f370920` 的精灵提交两臂分别进 `wf+0x170/+0x16c`，两层均消费单位 DNC 组 2。原始指令见 `evidence/raw/e0313-unit-model-queues.txt`。范围含建筑和普通单位主体。Destructable 的额外模型层 13、Doodad、其他精灵、组 3 与模型自带灯注册沿留。
- 复用 `skin_pose` 的骨世界与调色板、`palette_transform_vertex/normal`、`select_lights_e0304` 与 `vertex_light_e0304`，按放置原点限 8 盏。位置用现行放置矩阵，法线按固定管线的逆转置转换单位统一缩放和朝向。骨骼位置及法线仍共用同一调色板条目。顶点灯乘现有材质，Unshaded 和记录 bit0 旁路，alpha、队色与纹理动画沿现行路径。单位灯槽未装载时沿用原实例呈现。
- 验收覆盖正交法线、单位朝向与 Z 平移、单位组区别于地形组、Unshaded、逐实例提交、灯槽缺席，以及正式 DotA 入口酒馆试样。建筑影与地形投影接线单列。

### CUnit 模型实现与验证

- 两个 Play 入口复用 `UnitPoseLayer::step_world` 和单位 DNC 的 post-script 槽。采用原有 `{pos3,uv2,light4}` 顶点流，复用 `VertexNodeMap::palette_entry`、`unit_pose_palette`、`animation_pose`、`frame_uv_matrices`、`vertex_uv` 及 E-0304 灯核。无独立姿态的实例按相同帧毫秒重用共享动画和 UV 的采样，每模型每步缓存一次，仍以各自放置选灯。只上传灯项的实例沿现有带顶点缓冲的绘制段呈现，动画实例审计计数保留原义。放置逆转置遇零缩放轴按该轴无贡献处理。
- 定向回归：`cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）；放置光算式 1/1；`battle_unit_anim_integrate_e0332` 12/12（真 Footman、WARP 像素、地形槽独立、单位槽、生效与缺席、独立与共享动画覆盖）；`menu_shading_e0304` 10/10（共用材质灯门及 Unshaded）；`evidence_index_format` 6/6；要求真语料的 DotA 菜单 Play 酒馆用例 1/1。
- 自产 `game_client --headless` DotA 一帧 WARP 实呈现，提交 5320 个世界实例，其中 122 个单位姿态、101 个装饰姿态，退出 0。运行摘要另报首帧 `live_violations=1`，此处只采渲染提交读数。全量未跑（多窗口令）。

## 建筑影与视野格重新核对

- 已按 E-0259、E-0264、E-0318、E-0340、E-0336 核对类型旗写方、结构影活门与显隐撤贴。证据依赖本任务首节固定哈希与 `evidence/summaries/e0259-world-fog-shadow.txt`，原始转录双跑同哈希。范围限静态指令核对，零新 job。
- 证据索引定向回归 6/6。全量未跑（多窗口令）。
- 地图视野格契约取 E-0259 的初始化体 `6f232eb0`。复用 `world_entry::terrain_rect_input`、`TerrainRectInput::rect`（`6f724e60` 首末角）、`math::softfloat` 和 `FogOfWarGrid::new`。正式 `install_script_lane` 构建域时初始化，重装使用新域初值。无地形或无法构成正轴跨度时沿用该入口的既有默认域，以保留合成车道调用。
- 验收用 6×4 地形角、原点 (-256,384) 得 5×3 视野格、步长 8、两轴比例 1/128，初始位图含行末填充。再用真 DotA Play 的 129×129 地形角得 128×128、步长 128、原点 (-8192,-8192)、两轴比例 1/128。检查远端格和新执行域重装。单位圆域不可直接复用 JASS 圆域的半开写核。
- 未决：单位活半径的昼夜切换与特殊上限输入、活动视野重建的高度带及载运附项、普通移动的旧影位置、投影帧层接线。先交付已闭合的地图格域。

### 地图视野格实现与验证

- 正式脚本域按地形角矩形初始化视野格，重装建立新位图。无地形的合成脚本域保留既有 64×64 格及原点 (-4096,-4096)。该范围只产生地图格域和初始位图。
- `cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）。视野格单测 1/1，`battle_camera_fog_e0323` 6/6、`fog_core_e0259` 17/17、`game_camera_render_e0323` 4/4。要求真实语料的 DotA Play 用例 1/1，验证 128×128、(-8192,-8192)、两轴 1/128、远端格与车道重装。全量未跑（多窗口令）。

## 对局地形投影合帧契约

- E-0268 增补 A/B 的层 19、2、3、8、17、14、4、7、21 分别对应 UberSplat、投影、非水上影、两类地面标记、水和三个水后叠层站。E-0300 `6f73698c` 在 `6fbed448` 非零时才走 `6f7369b4` 提前投影。E-0134 的地形装载及 E-0300 的 `6f6cfc90` 对账确认该旗是编辑器分支。以 E-0300 的既有构造旗、可见门与 Fmt 2 深度态消费层 2。
- 帧输入为调用方已生成的 `ShadowProjectionGpu`。复用其纹理、`draw_all`、既有 `SplatFrame::submission_from` 的发射序、`SplatGpuPass` 的缓冲和 `TerrainWaterGpu::draw_slots`。有投影的地表帧共享地形及世界模型的深度，叠层缓冲逐帧只上传一次。范围是层 2 及其相邻地表站，模型带的队列归属与活动掩码写方单列。
- 验收用纯色地表、显式掩码与水的重叠像素，检查投影的同深度通过、水在投影之后，以及前方深度挡住投影。加叠层构造覆盖层 19 与回退层在投影两侧，验证分段共用上传。普通帧保留现有入口回归。

### 地形投影合帧实现与验证

- `Frame3d` 的地表输入可挂接投影。地表及世界模型输出的深度供层 19、2、3/8/17、14、4/7/21 连续消费。独立模型槽仍使用它原有的清深度通道，在投影合帧后绘制。窗口与离屏产品入口预留投影槽，活动掩码尚未供给，投影未启用。模型带分层、投影灯、建筑结构影活态与视野写方沿留。
- `cargo check -p war3 --lib --bin game_client` 退出 0，既有告警。`render_frame3d` 15/15、`render_splat_gpu_e0300` 5/5、`render_terrain_geoset_e0300` 13/13、`render_terrain_shadow_projection_e0300` 5/5。随后扩展的合帧用例 1/1，软件 GPU 实测同深度通过、地表遮挡后方投影、UberSplat→投影→地面标记、水后选圈以及三个 draw 的共用缓冲。全量未跑（多窗口令）。

### 代码审计 O-2

- 拆分 `render/terrain_shadow_projection.rs`，公开的 GPU 类型及接缝审计符号沿原路径再导出。与 HEAD 逐区段核对，忽略 rustfmt 尾逗号及着色器常量的父模块测试可见性后，搬迁体相同。投影数据与游戏行为不变，证据依赖沿用上节。
- `cargo check -p war3 --lib --bin game_client` 退出 0，既有告警。`rustfmt --check` 退出 0。`render_frame3d` 15/15、`render_terrain_shadow_projection_e0300` 5/5。全量未跑（多窗口令）。

## 活动窗到投影掩码契约

- E-0300 `6f740500→6f71e670→6f715ae0→6f742500`。用 `MapShadowPixels::compose_visibility_window` 在整个输入窗口插值、饱和合成、羽化，再以 `6f727210` 的边界位选择既有 `FogLutSet` 的表 0/1。两份内联表每窗只取一次。复用 `6f0eb9b0` 的 `row_convert_rgba8`/`row_convert_argb4`，把 BGRA 或 ARGB4444 暂存区转换为 GPU RGBA 字节。
- 输入是明确的当前强度格和半开、16 样点对齐矩形。块编号采用投影现有记录序 `col * block_rows + row`。只接受网格可完整分块的地图，保留 `6f7400f0` 的整块扫描与投影几何向上取整之间的末端块未决项。正式帧的活动强度写方沿留。
- 用 3×2 块非方图，从非零列开始取 2×2 块窗，验证编号、跨块样点混合、边界表、32/16 位非灰度值以及坏窗口、坏强度长度和未整块地图拒绝。复用集成套件的软件 GPU 像素读回，检查生成像素中的红蓝顺序。

- `cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）。活动窗单测 1/1、`render_terrain_shadow_projection_e0300` 5/5、`render_frame3d` 15/15，触及文件的 `rustfmt --check` 退出 0。单测首次运行的手写期望使用了错误的 alpha 端点，按原版 LUT 的 255 端点重算后通过。全量未跑（多窗口令）。

## 正式 Play 的结构影类型输入契约

- E-0264 `6f693981→6f66bf5f→6f335a00` 的类型影名与 E-0340 `6f64eaf6→6f335650` 的类型建筑旗分别投影。依赖 `War3Patch.mpq` 的 `Units\UnitMetaData.slk` 声明和地图优先的 `UnitUI`、`UnitBalance` 带。复用 `UnitObjDb::load_effective`、`objdb::project_unit_field` 的标准行、地图 `.w3u` 原版覆盖及自定义继承，接到 `WorldEntryChain::install_unit_object_db`。名字保持原字节，缺字段、`_` 或 `-` 不登记。建筑旗只由 `ubdg` 的非零整型置位，与名字的有无独立。
- 验收在原 DotA 正式 Play 查询 `n008/e00R/u00M` 的建筑旗与三条真实影名，复用 `StructureShadow::load` 和 `MapShadowPixels::stamp_structure_shadow` 在隔离网格上核对 24/46/57 个样点。补地图修改向量验证继承、禁用影名和建筑旗覆盖。正式实例的 Aroo、撤印和移动顺序沿留。

- 资源探针连续两次输出同哈希，原始摘录见 `evidence/raw/e0264-unit-shadow-type-assets.txt`。`cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）。要求真语料的 DotA 正式 Play 1/1，三个类型均有建筑旗，影名逐字匹配。结构影单测 6/6，覆盖三幅原版掩码贴印和合成 `.w3u` 继承/覆盖。全量未跑（多窗口令）。

## 覆盖块的视野目标与渐变契约

- E-0300 `6f7402d9`、`6f740336..47b`，目标格在明确的半开块窗内更新。复用 E-0259 `FogOfWarGrid::eval_state_words` 和该格的行步长，局部玩家掩码由调用方提供，状态 1/2/4 输出 255/128/0。两轴分别钳位到视野格末端。地形 bit9 关闭或无视野对象时将窗内目标清零。
- E-0300 `6f73fc80..cb8`、`6f73fd30..4f`，复用 `FogDepth` 和 `FOG_SCALE_16BPP/FOG_SCALE_32BPP`。输入为本块非负、可转换的时间差。按 `cvttss2si_i32` 截断 `dt*(255/scale)`，零替为 1，上限 255，然后逐格按当前到目标的有符号差限幅。在同一坐标域接通 `fill_visibility_mask_window`。块表遍历、置脏与上次时间存档由调用方提供，非法尺寸、坏窗或超出原版时间转换有效域的输入拒绝更新。
- 验收用宽 5、高 3、步长 8 的雾格和非零原点的 8×4 地图块窗，覆盖三态、共享位、两轴末端、禁用门及窗外不写。渐变涵盖两个色深、正负差、最长一步、刚好相等及无效输入；将当前强度传给已有掩码窗验收。

- `cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）。视野窗口单测 5/5（含原版两块插值对拍、目标到掩码端到端）；`fog_core_e0259` 17/17、`render_terrain_shadow_projection_e0300` 5/5。`rustfmt --check` 通过。全量未跑（多窗口令）。

## 单位创建建筑旗契约

- E-0264/E-0340 的 `6f64eaf6→6f335650` 写类型建筑旗。E-0318/E-0259 原始转录 `6f66c9ae..c9ba` 读取类型节点 `+0xb4`，非零时 OR `unit+0x5c` 的位 16，零时跳过。基准文件哈希与首节一致。复用对象库 `project_unit_field`、`StructureShadowTypes`，按现有 HP 表的装配顺序向创建漏斗供给同一目录。位掩码归 `unit_attrs::unit_flags_5c`，供创建、`IsUnitType` 的 STRUCTURE 分支和原位掩码使用。
- 验收在正式 DotA Play 断言地图上的 `n008/e00R/u00M` 实例均置位，重装脚本域后用 `CreateUnit` 和 `IsUnitType` 检查建筑、普通单位及未知类型。无对象库时创建不置位。已创建实例的换型和结构影撤贴由原版生命周期路径处理。

- 对象类型目录迁到 `objdb`，脚本创建与结构影查询共享同一份目录。正式 DotA Play 真档 1/1，`jass_enum_rng_e0269` 19/19、`unit_ack_e0213` 14/14、结构影单测 6/6。`cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）。全量未跑（多窗口令）。

## 单位创建扎根旗契约

- E-0336 扎根增补、E-0259 原始转录 `6f4192eb`。创建能力列表中的别名经 AbilityData 的 `code=Aroo` 分派到 `6f419230`，置 `unit+0x5c` 位 27。复用已随正式 Play 装入且随脚本域重装的 `UnitInitTable::is_rooted`，与位 16 分开写入。将 `unit_ack::CUNIT_FLAGS_BIT27` 指向同一位常量，保留旧读面。
- 验收真 DotA 地图实例的 `e00R` 置位、`n008/u00M` 清位。脚本域重装后以 `CreateUnit` 检查同一组，并覆盖普通、未知类型。无初始表的合成域沿用清位。动态添加和移除 Aroo、扎根注文及覆盖资源影响沿留，不能以初始表替代活动能力。
- 活动视野重建需补核 `6fbec4cc` 上限写方、旗门的特殊上限、昼夜切换重算、地图高度带供给及载运 Acar。正式投影帧继续等候这些输入。

- 真 DotA Play 1/1，`battle_unit_anim_e0336e` 8/8、`jass_enum_rng_e0269` 19/19、`unit_ack_e0213` 14/14。`cargo check -p war3 --lib --bin game_client` 退出 0（既有告警）。全量未跑（多窗口令）。

## 正式 Play 的水面光照契约

- E-0313 的 `6f3682cf` 给水层 14 选择正常 DNC 组 2。E-0300 增补十二的 `6f737960→6f73a830→6f0cc650(8, center)` 按地形块球心选灯，格式 (0,3) 配常量法线 (0,0,1)。E-0304 的带色格式使用顶点 RGB 作环境光和漫反射材质，保持顶点 alpha，之后与纹理调制。沿用 `water_lighting_to_state` 的 8/9 分支，两档都禁深写。
- 复用 `GeosetFaceCpu::block_light_centers`、地形的 `BlockLighting` 与共用 `vertex_light`。水槽跳过无水块，按槽保留地形块索引以供应准确球心。窗口和离屏用与 CUnit 模型同一帧的 `WorldScene::unit_lights`。沿留强制组 3、全局水色调与活态视野色。
- 定向验收软件 GPU 的非白顶色水槽，分别供应法线正反方向灯，核对 RGB 调制和 alpha。验证同一灯下的无光照档保持原色，既有合帧用例继续覆盖水层顺序与深度。

- `cargo check -p war3 --lib --bin game_client` 退出 0，既有告警。`render_frame3d` 15/15、`render_terrain_geoset_e0300` 14/14、`render_terrain_water_e0300` 11/11。新像素用例先纠正取样点到水槽内，再按现行 sRGB 纹理解码核算蓝道。DotA 水行 `CSha` 为 `lighting=0`，自产 `game_client` 离屏一帧实呈现 5320 个世界实例及 19560 个水像素，退出 0，`live_violations=0`。启灯档由 WARP 像素验证。全量未跑（多窗口令）。

## 结构影撤贴与块标脏契约

- E-0264/E-0259 原始转录 `6f64c1e0`、`6f67c700`。复用 `render::unit_shadow::ShadowLifecycle` 和 `game_input::unit_ack::flags5c_gate`，由调用方给当前 flags、活 Aroo 是否存在和结构影名。初始显示命中门且名字非空时发贴印、记 -2。-2 收到隐藏时撤印、记 -3，-3 收到显示时重走门、最终写 -2。清除仅对 -2 发撤印，复位到 -1。`+0x264` 的初值 1 及显隐写方同档。验收覆盖重发、重叠影印、隐藏时清除、重新显示门、换型的撤后贴及空名。普通影柄及其释放由已有分支负责。
- E-0264 的 `6f713920→6f72fa40` 从半开样点矩形得到地形块 `+0x4e` 位 2 的范围。复用 `MapShadowPixels::stamp_structure_shadow` 的 `[x0,y0,x1,y1]` 返回；原版参数顺序为 `[y0,x0,y1,x1]`，行主序按 `y * (width_cells >> 2) + x`，上界加 15 再除 16。验收用非方图和跨块影印断言行列，以及部分尾块的裁剪。后续 `6f742500` 的掩码记录仍用现成的 `dirty_blocks_for_rect`。
- 范围为显式触发站的网格消费。正式脚本的活 Aroo、旧位置及同帧事件顺序仍需接入，活动视野掩码的写方沿用前节未决项。

- 定向验证：`cargo check -p war3 --lib --bin game_client` 退出 0。结构影 lib 7/7、`team_shadow_e0264` 8/8、`render_terrain_shadow_projection_e0300` 5/5。全量未跑（多窗口令）。

## 正式 Play 创建时的结构影

- E-0336 的共享创建漏斗在 `6f65a3be` 进入 `6f66c930`。校读 `evidence/raw/out-20261116165637-ev-p2-deathsource-i-verdict-bhd2.json` 的成功反编译与 E-0259 原始转录 `6f66d714/d71f`，确认初始化（含重建）在 `0xd014a` 发射后调用 `6f64c1e0(0,0)`、`6f64c1e0(1,0)`。新单位的清除臂因主影初值 -1 无效果。E-0250 的 `6f66ca86→6f635de0` 已在该站前写位置提供者，`6f64c20f/217` 再读现位。复用 `TickExecCore::unit_position`、`MapDomainRect::clamp` 与现有 32 单位钳制余量。产品放置链仍缺原版邻位搜索与碰撞调整，影印使用现有放置终值。
- E-0264/E-0249/E-0298 资源和样点复用 `StructureShadowTypes`、`read_world_asset`、`StructureShadow::load`、`ShadowLifecycle::show_structure` 及 `MapShadowPixels` 的贴印与相交块编号。按已生效建筑影名去重，资源链为地图优先、安装补位。正式 Play 在脚本运行前供应地图静态影和解析后的掩码，重装脚本域以静态影重建活网格。创建时以初始能力表给 Aroo 门，普通单位或空影名不贴印。
- 验收真 DotA 地图实例改变结构影计数且静态位不变，重装后回到原始静态影。以 `CreateUnit` 和 `CreateUnitAtLoc` 创建两个同点酒馆，断言 24 个样点计数从 0 递增到 2，再验树形建筑、普通及未知类型。后续显隐、承伤死亡、移动旧位置、动态 Aroo 及活动掩码在各自触发站接入。

- `cargo check -p war3 --lib --bin game_client` 与 `cargo check -p war3 --no-default-features --lib` 退出 0（既有告警）。真 DotA 正式 Play 1/1，结构影 lib 7/7，`team_shadow_e0264` 8/8，`render_terrain_shadow_projection_e0300` 5/5。全量未跑（多窗口令）。

## RemoveUnit 撤除已贴结构影

- E-0253 `6f1f2f80` 的单位门经 `vt+0x84` 后进 `6f676f60(1,1)`，E-0336 `0xd0164→6f67edd0→6f656da0` 到 E-0264 `6f64c1e0(0,0)`。逐站复核了已登记的 `deathsource-j-callers`、`deathsource-i-verdict`、`deathsource-f-ecxflow`、`deathsource-e-processor` 四份 raw 成功反编译，目标哈希同前。仅把此结构影清除站接到现有 `RemoveUnit` 分支。
- 复用 `ShadowLifecycle::clear_structure`、同一贴印函数及块标脏。记录创建实际贴印的名字和钳制后的 XY，撤销产品网格中的同一次写入。原版清除站读单位当前位置，产品因移动影印同步未接线，撤贴采用已贴点位。承伤、显隐、移位、动态 Aroo 和完整移除时序沿留。
- 验收沿用 DotA 真档创建接线用例，两个同点酒馆逐次移除，检查首次只减本单位的 24 个样点、重复移除无变化、第二个移除后逐字节恢复基准影。另验普通和未知类型空印，边界位及静态位随恢复检查。

- `cargo check -p war3 --lib --bin game_client` 与 `cargo check -p war3 --no-default-features --lib` 退出 0（既有告警）。真 DotA 正式 Play 1/1，通过逐次撤印、重复移除与基准影恢复。全量未跑（多窗口令）。

## 投影掩码的生效档配色

- 复核了 Game.dll 与 War3.exe 基准哈希。E-0300 增补九 B8/D/I1 原始转录 `6f729fc0→6f701d50→6f701fb0→6f18aff0` 确认 `[FogOfWar]` 颜色以 A/R/G/B 顺序取整数低字节，缺节、缺键与缺项保留预置 0。原版按当前掩码模式取 Black 或 Dark 本对键，现有 LUT 对象一次装配两种模式。复用 `profile::parse`、`Section::value`、`FogOfWarColors::pack` 及安装档生效链。
- 同份转录 `6f18ac30..6f18ac69` 明确了单引号后至第二个引号、NUL 或四字节上限的大端移位，另一臂走 MSVCR120 `strtol(...,0,0)`。整数站下沉到 `profile`，战役按钮保留现有的单引号拒绝接口。验收覆盖数值低字节、八进制停在首个无效位、32 位有符号饱和、FourCC、缺项、缺节和忽略第五项。
- 真档 `UI\\MiscData.txt` 由 `War3Patch.mpq` 胜出，9954 B，SHA-256 `d097d3cbb4a03719a97591900b45ab42fdb847385819c3d5e7dd7b47d7d9b516`。复用 E-0300 I1 的 20 行 LUT 向量和投影套件。正式帧活动强度继续取决于单位视野重建，合成验收显式供给强度。

- `render_terrain_cliff_shadow` 18/18（含真生效档及 20 行原版 LUT 向量），`render_terrain_shadow_projection_e0300` 5/5（含 WARP），`battle_campaign_cam_e0323` 12/12。首跑纠正真档 FoggedTerrain 的手写期望为 RGBA `[16,16,32,170]` 后通过。默认 `cargo check -p war3 --lib --bin game_client` 与 `cargo check -p war3 --no-default-features --lib` 退出 0，既有告警。全量未跑（多窗口令）。

## ShowUnit 的结构影显隐

- 已复核固定目标哈希。E-0318 §⑧ 的 JASS 包装经 `vt+0x84` 隐藏或 `vt+0x80` 显示。E-0264/E-0259 的 `e0264-d-hosts-shadows`、`e0259-l-sightvision`、`e0264-g-corpse-render`、`e0264-h-bloodbar-team` 成功反编译闭合 `6f66abb0→6f66abd0(1,0)→6f67c700(0)` 和 `6f67c4d0→6f67c700(1)`。两路均要求隐位实际变化、单位死亡旗 bit8 清。E-0253 的闹鬼金矿基座也经相同隐藏槽。
- 两个产品入口复用 `appearance::show_unit`，影状态复用 `ShadowLifecycle::set_structure_visible` 与现有结构影的钳位、网格叠加和标脏。用已写入的点撤影，重显时以当前点贴印。产品以创建能力表给 Aroo 输入，动态增删、换型及移动站的旧影同步仍待接入。只撤产品实际贴入的影，避免哨兵变化后把重叠单位的计数误减。
- 真 DotA Play 验收从两个同点酒馆开始，隐藏一个后仍有一份 24 样点印，重复隐藏保持不变，显示恢复两份，重复显示保持不变。隐藏状态移除只移除本实例记录，另一份保持，再移除余下单位并按字节对拍基准网格。加死亡旗与普通单位门。

- 要求真语料的 DotA Play 1/1，含死亡旗及普通单位门、同点显隐和两份影逐次清理。闹鬼金矿 3/3、结构影集成 8/8、地形投影 5/5。默认 `cargo check -p war3 --lib --bin game_client` 和无默认 feature 的 lib 检查退出 0，既有告警。全量未跑（多窗口令）。

## 活动视野的地形高度与单位类型输入

- 核对固定目标哈希，先读 E-0259/E-0250/E-0314/E-0313/E-0229 和原始转录。新增 E-0259「地形高度带与单位视野输入」及两份确定性原始摘录。复用 `e0300-w44e-zero.py` 的 PE 映射和反汇编、`StdBand` 的 SLK 解析。两份原始输出双跑同哈希，零 REA job、启动与 attach。纯证据变更，全量未跑（多窗口令）。
- 写码范围为正式对象库从 `UnitBalance` 和 `.w3u` 取得昼夜基础视野。复用 `UnitObjDb::load_effective`、`project_unit_field`、当前 `install_unit_object_db` 与 `install_script_lane` 的装载顺序。分别保留两个原始整型字段及缺项。共享目录由创建后的单位类型读取，脚本域重装仍供应同一地图源。验收真 DotA 的 `n008/e00R/u00M/hfoo` 对照证据数值，另验 `.w3u` 单字段覆盖与自定义继承。
- `6f2323c0` 的雾格高度带写核已核对。附加高度表生成、特殊半径上限、逐帧涂写和地形 bit9 模式写方仍有缺口。正式活动投影保留待接状态。
- 证据索引格式定向回归 6/6。
