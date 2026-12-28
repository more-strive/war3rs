# war3rs 当前架构

本文描述仓库在 **2026-11-25** 的实际代码结构（前版 2026-11-14，当时尚无菜单流程统一实现、JASS 编译执行与世界运行链；2026-12-03 文档账目窗只把 §1、§5、§7 的状态句对齐到 `12a61a17` 实测读数并逐句注明来源，其余叙述仍是 2026-11-25 快照）。它是实现现状说明，不是完整还原计划；证据事实以 [`EVIDENCE.md`](EVIDENCE.md) 为准，阶段目标以 [`PROJECT.md`](PROJECT.md) 为准，逐轨道进度以 [`TRACKS.md`](TRACKS.md) 为准。

> 2026-12-28 架构复查的最新实测读数（规模/依赖/测试面）与优化候选 O-1..O-11 见 [`ARCHITECTURE_OPTIMIZATION.md`](ARCHITECTURE_OPTIMIZATION.md)；本文正文仍是 2026-11-25 结构快照（局部状态句对齐到 12-10），过期表述以该复查档与代码实测为准。

## 1. 工作区与构建边界

仓库是一个 Rust workspace：

```text
war3rs/
├─ crates/war3             核心库、解析器、菜单与对局运行链、渲染；另含三个程序入口
└─ crates/war3-recorder    Windows 原版侧动态验证工具，不属于成品运行时
```

`war3` 默认启用 `render` feature，因此默认构建包含 `wgpu 30.0.2`、`winit 0.30.13` 和 `pollster 0.4.0`（`12a61a17` 的 `Cargo.toml` 钉值）。可选能力门：`win32`（真窗口后端）、`fontraster`（FreeType 字形栅格化）、`harness`（动态验证场景与 diff，零依赖门）、`harness-render`（帧哈希对拍）。它们不会自动改变核心数据模型；默认门禁 `./war3rs.ps1 test` 不覆盖 `win32`、`fontraster`、`harness-render` 的门后代码。`harness` 是例外：`war3-recorder` 以 `features = ["harness"]` 依赖 `war3`，`--workspace` 解析时 feature 统一，门禁实际在 `render + harness` 下编译 `war3` 并运行门后用例（`12a61a17` 实测见 §5）。

## 2. 总体分层

```mermaid
flowchart TD
    A[原版文件与资源] --> B[基础解析层]
    B --> C[资产与 UI 数据层]
    C --> D[menuflow 菜单流程 / Glue 屏幕模型]
    C --> E[地图与 GameSession]
    E --> F[输入 / 命令队列]
    E --> G[JASS 编译执行与世界运行链]
    G --> H[HUD 快照 / 世界场景]
    D --> I[运行宿主]
    H --> I
    I --> J[Frame3d / DrawList]
    J --> K[wgpu + winit 呈现]
    L[测试与 harness] -.验证.-> B
    L -.验证.-> I
    M[war3-recorder] -.原版侧事实流.-> L
```

代码中的“层”主要通过模块边界表达，并非多个可独立发布的库。解析器和纯模型可以在没有窗口或 GPU 的情况下测试；窗口、GPU、字体栅格化和动态 harness 由 feature 控制。

## 3. 核心库模块

### 3.1 基础格式、装载与身份

- `pe`、`rtti`、`imports`：PE 段、MSVC RTTI/vtable 和导入/导出静态分析。
- `storm`、`mpq`：Storm 序号语义、MPQ 查找、解密、压缩解码（含 Huffman/ADPCM 解码器）和覆盖序。
- `loader`、`loadsrc`、`boot`、`gamemain`：War3.exe → Game.dll 的启动、命令行、门控与装载序。
- `blp`、`tga`：贴理解码。
- `replay`、`save`、`profile`、`slk`：录像容器、存档会话、配置 profile 和 SLK 对象数据文本格式。
- `objdata`、`objdb`、`soundinfo`：对象数据装载链与有效定义查询、单位音效变体表。
- `mapload`：地图容器与 `war3map.*` 头族（w3e／w3i／units.doo 等）。

这一层输出结构化 Rust 数据，尽量不携带窗口或 GPU 状态。

### 3.2 UI 定义、资源与菜单

- `fdf`、`framedef`、`frametype`：FDF 词法/语法、布局求值、属性、继承、帧工厂和帧类型。
- `font`：字体注册、标记文本、字形 provider；FreeType 栅格化由 `fontraster` 门控制。
- `assetreg`、`assetflow`、`uidref`、`model`：版本化资源名、资源池、UI 资源引用闭包，以及 MDL/MDLX 模型容器与分节解析。
  - 2026-12-04 拆分后，`model.rs` 保留容器数据模型和公开入口。`model/container.rs` 分派 22 个分节，同目录的 `mesh.rs`、`camera.rs`、`nodes.rs`、`emitters.rs` 和 `events.rs` 各自承载相关记录与解析。
- `glue`、`dialog`：屏幕静态表、屏幕管理器、事件链运行期、逐页纵向状态机、弹窗族与对话框。
  - 2026-12-04 第二轮拆分后，`glue/w3gs.rs` 保留读原语，同目录的 `tcp.rs`、`udp.rs`、`turn.rs` 与 `stat_string.rs` 承载协议各体。`glue/evtrt.rs` 保留运行时结构、锚表与 cases 登记，同目录的 `register.rs`、`dispatch.rs`、`timers.rs` 与 `options.rs` 以分文件 impl 承载 `EventRuntime` 的方法族。
- `menuflow`：菜单流程统一实现（装配、运行期状态机、鼠标面、在窗运行）；`menu_preview` 与 `game_client` 菜单相位共用同一实现。
- `prefs`、`audio`、`live_state`：偏好值、音频编排与后端契约、外部观测进入 Live 的显式门。
  - `audio.rs` 定义静态音频契约和公开入口。`audio/` 下的 `backend.rs` 定义播放接口与后端，`director.rs` 编排屏幕与事件音频，`pool.rs` 装载资源并维护池状态，`pooled_playback.rs` 处理变体选择和池化播放。

### 3.3 会话、输入、脚本与世界

- `game_session`：地图装载管线、对象数据合入、会话命令与录像记录接点。
- `game_input`、`input_ring`：输入来源归一、四去向路由、镜头/命令队列总线、对局选择域与控制组。
- `camstate`、`netcmd`、`netsession`、`hudframes`、`game_hud`：镜头状态、单位操作命令、会话状态机、HUD 帧族绑定与快照。
  - 同轮拆分：`camstate.rs` 保留 native 注册表与域序常量，`camstate/pause_hosts.rs` 与 `camera.rs` 分别承载暂停-恢复编排契约模型与 `GameCamera` 状态机。`hudframes/slot3_events.rs` 保留事件键、槽位枚举与状态结构，`slot3_events/dialogs.rs` 承载分发入口与八个对话框处理族。`game_hud.rs` 保留结构体、访问器与槽3 桥，`game_hud/` 下的 `bind.rs`、`result_dialog.rs` 与 `first_frame.rs` 以分文件 impl 承载 `HudRuntime`。
- `jass`、`script_runtime`：JASS 注册表全表与指令流契约；源码→指令流编译器、指令流解释器、GameTick 执行域（JASS/Trigger/Timer 三面 native 桥）、触发器对象宿主与事件注册族、软浮点数学与 RNG。
  - `script_runtime/compiler.rs` 定义编译入口、公开类型和共享发射状态。`compiler/lexer.rs` 扫描源码，`compiler/expr.rs` 编译表达式，`compiler/stmt.rs` 编译语句及控制流。2026-12-28 O-4 起为 lib 内 `script_runtime::compiler`，`game_client`、`war3_game` 和相关集成测试统一经 `war3::script_runtime::compiler` 消费（不再 `#[path]` 双编译）；`script_bootstrap` 与 `session_hud` 同批迁入 `script_runtime::script_bootstrap` 与 `game_hud::session_hud`。
  - 自 `68494a90`（2026-12-04）起，`script_runtime::tick_exec` 提供 `TickExecCore` 和公开导出。`tick_exec/runtime.rs` 管理 VM 会话与定时器，同目录的 `events.rs` 与 `journal.rs` 承载事件分发与日志回放，`native.rs` 调度 `native/` 下的实现。
  - 同轮拆分（`2a09cd58`）：`player_trig_geom_natives.rs` 保留辅助表、分发入口与同步钩，四族分派迁入 `player.rs`、`timer_unit.rs`、`geom_region.rs` 与 `trigger_coroutine.rs`；`spell_natives.rs` 的参数解析与运行期门分别迁入 `resolve.rs` 与 `gates.rs`；`vm_exec.rs` 以显式 `#[path]` 声明 `real_math.rs`、`natives.rs`、`host_state.rs` 与 `interpreter.rs`，`#[path]` 双编译 harness 照常工作。
- 世界运行链：`worldstart`（初始化序）、`worldclock`（时钟泵）、`session_runtime`、`world_entry`（主菜单→地图装载→世界初始化→GameTick 的入口接缝）、`tick_runtime`／`tick_consumers`／`world_events`（世界 tick 消费链）、`frame_driver`（headless 确定性帧驱动）、`world_state`／`world_entities`／`entity_store`／`world_prelude`（世界快照、实体仓与前置快照）。
  - 同轮拆分（`c1655c4c`）：`world_entry.rs` 保留契约类型、链结构体与 HUD/选择/序曲投影，`world_entry/` 下的 `script.rs`、`phase.rs`、`drive.rs` 与 `commands.rs` 以分文件 impl 承载 `WorldEntryChain` 各族（`drive.rs` 兼载帧内 host 桥）。`tick_runtime.rs` 的宿主契约 trait 迁入 `tick_runtime/host.rs`（显式 `#[path]`）。`runtime_host.rs` 保留阶段/事件/结果类型，`runtime_host/session.rs` 与 `world.rs` 承载 `GameHost` 的会话族与世界族。`replay.rs` 保留容器解析与写侧构造器，`replay/records.rs` 与 `recorder.rs` 承载记录外层/回放走查与记录侧编排。`entity_store.rs` 的战斗生命周期子层迁入 `entity_store/battle.rs`。
- `world_runtime`：世界运行时装配及其子模块——移动（`motion_chain`／`motion_exec`／`movement`／`unit_orders`）、战斗（`attack_*`／`receive_damage`／`damage`／`combat_rules`）、生产与资源（`production*`／`economy`）、采集（`harvest`）、迷雾（`fog`）、寻路与订单验证（`pathing`／`order_validation`／`formation_band`）、区域检测与尸体腐化、软浮点 ABI。
  - 同轮拆分（`0009c235`、`d655376f`）：`order_validation/` 下的 `probe.rs`、`validate.rs` 与 `fallback.rs` 承载三族验证；`motion_chain/` 分 `journal.rs`、`intake.rs`、`drive.rs`；`motion_exec/` 分 `step.rs`、`queue.rs`、`g_list.rs`；`attack_chain/` 分计时、死亡、命中站、增补锚表、效果装配族与到期发射体八文件；`receive_damage/` 分软浮点除、GamePlay 常量、护甲、生命域、输入域与 journal 六文件；`motion_pathfind/` 分 `grid.rs`、`astar.rs` 与 `waypoint.rs`。

## 4. 窗口、渲染与运行宿主

### 窗口层

`window` 提供窗口创建契约、Win32 后端、wndproc、输入预过滤、事件泵和 Recording 后端。`win32` feature 打开真实 Win32 FFI；默认测试可使用记录后端验证消息序列。

### 渲染层

`render` 只在 `render` feature 下编译，主要模块按面分组：

- 呈现与 UI：`params`、`shell`、`adapter`、`present`、`frameui`、`gpu_ui`、`quad`、`texture`、`device`、`atlas`。
- 帧组合：`frame3d`（Terrain→Model→HUD 固定绘制序）、`game_frame`（对局帧装配）。
- 模型与动画：`model3d`、`anima`、`drawpass`、`geoset_anim`、`model_lights`、`particles`、`scene_lights`。
  - `model3d.rs` 定义公开入口和渲染器状态。同目录下的 `mesh`、`camera`、`pipeline`、`animation`、`shading`、`particles` 和 `draw` 分别负责网格组装、相机、管线装配、动画、光照与雾、PRE2 粒子和绘制提交。
  - `anima.rs` 定义骨架状态、变换和姿态求值入口。`anima/` 下的 `interpolation.rs` 处理键轨插值，`palette.rs` 构建蒙皮调色板并应用顶点变换，`tests.rs` 收录骨架动画单测。
- 地形：`terrain`／`terrain_mesh`／`terrain_gpu`／`terrain_art`／`terrain_blend`／`terrain_textured`／`terrain_normal`／`terrain_geoset`／`terrain_geoset_gpu`／`terrain_geoset_source`／`terrain_overlay`／`ground_pass`。
  - 同轮拆分（`a432f533`、`588d9fe4`）：`terrain_geoset/` 分 `pure_fns.rs`、`build.rs` 与 `raster_oracle.rs`；`terrain_cliff_band/` 分矩阵、带消费域、条目、放置、吸附、类型纹理、重放置与规范串八文件；`terrain_overlay/` 分 `coverage_source.rs`、`mesh.rs`、`plan.rs` 与 `gpu.rs`；`frameui/layout.rs` 承载布局求值器，`frameui/walk.rs` 承载槽9 序遍历与发射；`atlas/providers.rs` 承载字形 provider 实装，`atlas/emit.rs` 承载递归出字与字体参数提取。
- 世界场景：`world_scene`、`entity_binding`／`entity_model_source`／`entity_render`、`selection_circle`、`team_colors`、`unit_shadow`。
- 设备带与坐标：`viewport_station`、`vstream_station`、`world_coords`、`camview`。

`wgpu` 是重建侧的当前 GPU 后端。原版证据中的 Game.dll 渲染导入面仍以 OpenGL 为主要锚点，两者属于“原版行为证据”和“重建侧实现后端”两个不同层次。

### 运行宿主与入口

`runtime_host` 把菜单 Play 边沿、地图装载、`GameSession`、HUD DrawList 和退出返回串成结构级生命周期，并持有正式世界域（`WorldRuntime`＋`TickRuntime`）——世界驱动只有 `world_tick_frame` 一条路径（旧世界接缝预留面已于 2026-12-07 架构刀 R4 销账）；它不声称实现完整世界模拟。

三个程序入口：

- `game_client`：正式入口。`--map` 缺席为菜单相位（`menuflow`）；`--map` 在场为对局相位（窗口化呈现或无头离屏，对局入口地形走 Geoset 主路径）。
  - 自 `1c7279c7`（2026-12-04）起，`bin/game_client/main.rs` 负责相位分派、安装根校验与世界入口装配。`cli`、`client_host`、`frame_run`、`headless`、`windowed`、`terrain` 分别承载参数解析、宿主接线、帧记账、无头呈现、窗口呈现与地形装配。
- `war3_game`：headless 帧驱动入口（无墙钟、双跑同输出；开跑站、时间戳与记录流均为显式输入）。
- `menu_preview`：主菜单预览包的薄壳（`package-milestone` 交付面），要求 `render + fontraster`。

## 5. 验证工具链

`harness` 提供场景 schema、计划、事件/指标 diff、渲染 runner 接口和 K2 标定断言；`harness-render` 增加帧哈希消费面。`war3-recorder` 在 Windows 原版侧通过 SendInput/PostMessage、DXGI Desktop Duplication 和 WASAPI loopback 生成哈希事实流。它不注入 DLL、不参与成品运行，也不把原始媒体提交到仓库。

测试按证据 ID 拆分为大量 `crates/war3/tests/*` 集成测试。审计类测试打印支持面台账：`melee_closure_audit_e0269` 只断言 116 名不落「不在注册表」、不锁支持数（`12a61a17` 实测 Armed 116／未转录 0）；`native_coverage_audit_e0211` 不锁全表总数，但对已清零的族加了有臂数锁——该文件现有 15 例＝2 例台账＋12 例族级锁＋1 例全表归零锁（`whole_table_zero_unsupported_and_item_e0309_remain33_armed`，R95 `f5a03a80`；`70213a2f` 全量门实测 15/15；族级锁清单以该文件的测试用例为准；文件头「例外」段只列了最早两族 E-0311、E-0319）。常用门禁是：

```text
./war3rs.ps1 test
./war3rs.ps1 build
```

涉及渲染的测试需要 `render` feature；涉及真实字体栅格化的测试还需要 `fontraster`。`harness` 门后用例经 `war3-recorder` 的依赖统一随 `--workspace` 门运行——`12a61a17` 实测 lib 886 条含 `harness::` 46 条（`cargo test -p war3 --lib` 为 840 条），`harness_consumer_e0107`／`harness_e0107`／`harness_k2_calibration` 三个门内套件同样在跑。GPU 适配器不可用、真机运行期和原版动态采集属于环境或他机验证边界，不能由 headless 测试结果替代。

## 6. 关键数据流

### 菜单到呈现

```text
偏好/安装根
  → MPQ 覆盖序与 FDF/字体/BLP/MDX 资源
  → menuflow 运行期（Glue 屏幕、事件链、弹窗模态门）
  → FrameUI DrawList ＋ 菜单模型带
  → GpuUiRenderer / FramePipeline
  → wgpu surface 或离屏纹理
```

### Play 到对局帧

```text
Glue Play 请求
  → LoadSession / mapload
  → WorldEntryChain（世界初始化、JASS 脚本车道、世界 tick 消费链）
  → FrameDriver（输入采集→命令泵→世界单泵→HUD 面→RenderFrame 通知）
  → Terrain / 模型 / HUD 的 frame3d 组合
  → 离屏或窗口呈现
```

任何未闭合的证据面都应通过 `Pending`、`Unsupported` 或结构化错误暴露，不能由上层静默补默认行为。

## 7. 当前边界

当前架构已具备解析、UI 数据模型、菜单纵向链、JASS 编译与执行、世界运行链和 wgpu 呈现切片，但仍不是完整 War3 客户端：

- 自主运动未闭合：运动执行核的运行期常量（七 cell 静态初值）与到期派发目标体已按 E-0250 增补四取证并落码（对局台账 R34／R35），单位行走每帧步进链与 A\* 路径内核亦已落码（R40／R43／R55）；残面＝他机最小 2 项运行期核验与静态可选项（见 `TRACKS.md` TR-BATTLE）。
- 脚本接口面：common.j 声明的 1160 名 native 中 1160 名有臂（ArmedOk 1108／ArmedReject 52），TableUnsupported 0 名；全表 1291 名为 ArmedOk 1157／ArmedReject 134／TableUnsupported 0——`70213a2f` 桥级台账实测（`12a61a17` 时点：common.j 有臂 1120〔ArmedOk 1068／ArmedReject 52〕、TableUnsupported 40，全表 ArmedOk 1199／ArmedReject 52／TableUnsupported 40；其后 R94 `577570de`、R95 `02e19595`＋`f5a03a80` 入桥归零）。有臂不代表行为闭合（台账见 `native_coverage_audit_e0211`）。
- 生产真完成站已取证（E-0256 增补八，对局台账 R75）并落码（PO1 消费提交 `7eaab4ab`，U-PO1..U-PO3 沿留）；寻路内核已落码（A\* 四体与路径收口 C24..C32，R43／R55），残面＝他机 2 项运行期核验与静态可选项。
- AI 脚本域 130 名（入口 6＋AI 专属 124）已按 E-0330 AI1–AI8 落码（对局台账 R79，`5acbe048`；两臂勘正 `a927d961`）；AI 线程驱动路径产品侧已接线——直跑部分 R82（`cd3edf96`）、生产入口三文件供给面 R88（`3923ba70`：`game_client` 脚本启动链 config 前装配 E-0130 生效序供给器）、首跑→Sleep 挂起→GameTick 定时唤醒→自保存位置续跑全链 R90（`b0b7037d`／`aedd92ca`，消费 E-0330 增补二 §3.1–3.7）；沿留 U-AIC2（线程定时不入 `world_state` 存档线）／U-AIC3（`EvalHeroSkill` 上游英雄回调调用点）／U-AIC4（`0xd01c2` 扫描定时与线程解耦），U-AIC1（软 fmod 余量 12 ulp）已由 R93 `67ac4014` 取证销案、产品替换已由 R96 `094dd23c` 落码（E-0330 增补三；`world_runtime/ai/timer.rs` 余量核改 `soft_fmod`，新套件 `battle_fmod_e0330` 9/9）。
- 生产路径音频后端为 Null，没有真实声音输出。
- 原版运行期一致性目前没有任何功能面通过验收（现行口径见 PROJECT.md／TRACKS.md）。
- 联网客户端表面、网络服务端和最终成品入口属于后续工作。
