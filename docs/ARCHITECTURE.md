# war3rs 当前架构

本文描述仓库在 **2026-11-14** 的实际代码结构。它是实现现状说明，不是完整还原计划；证据事实以 [`EVIDENCE.md`](EVIDENCE.md) 为准，阶段目标以 [`PROJECT.md`](PROJECT.md) 为准。

## 1. 工作区与构建边界

仓库是一个 Rust workspace：

```text
war3rs/
├─ crates/war3             核心库、解析器、会话模型、UI 与渲染切片
└─ crates/war3-recorder    Windows 原版侧动态验证工具，不属于成品运行时
```

`war3` 默认启用 `render` feature，因此默认构建包含 `wgpu 30.0.1`、`winit 0.30.13` 和 `pollster 0.4.0`。`win32`、`harness`、`harness-render` 和 `fontraster` 是额外能力门；它们不会自动改变核心数据模型。

## 2. 总体分层

```mermaid
flowchart TD
    A[原版文件与资源] --> B[基础解析层]
    B --> C[资产与 UI 数据层]
    C --> D[Glue 菜单/屏幕模型]
    C --> E[地图与 GameSession]
    E --> F[输入/脚本/录像接口]
    E --> G[HUD 快照]
    D --> H[运行宿主]
    G --> H
    H --> I[DrawList / FramePipeline]
    I --> J[wgpu + winit 呈现]
    K[测试与 harness] -.验证.-> B
    K -.验证.-> H
    L[war3-recorder] -.原版侧事实流.-> K
```

代码中的“层”主要通过模块边界表达，并非多个可独立发布的库。解析器和纯模型可以在没有窗口或 GPU 的情况下测试；窗口、GPU、字体栅格化和动态 harness 由 feature 控制。

## 3. 核心库模块

### 3.1 基础格式、装载与身份

- `pe`、`rtti`、`imports`：PE 段、MSVC RTTI/vtable 和导入/导出静态分析。
- `storm`、`mpq`：Storm 序号语义、MPQ 查找、解密、压缩和覆盖序。
- `loader`、`loadsrc`、`boot`、`gamemain`：War3.exe → Game.dll 的启动、命令行和门控结构。
- `blp`、`replay`、`save`、`profile`、`slk`：纹理、录像、存档、配置 profile 和对象数据文本格式。
- `mapload`、`objdata`、`objdb`：地图容器、`war3map.*` 文件和对象数据读取。

这一层输出结构化 Rust 数据，尽量不携带窗口或 GPU 状态。

### 3.2 UI 定义、资源和 Glue

- `fdf`、`framedef`、`frametype`：FDF 词法/语法、布局求值、属性、继承、帧工厂和帧类型。
- `font`：字体注册、标记文本、字形 provider；真实 FreeType 栅格化由 `fontraster` 门控制。
- `assetreg`、`assetflow`、`uidref`：版本化资源名、资源池、MPQ 内容到 BLP/纹理数据的链接。
- `glue`、`dialog`：主菜单和子屏幕、屏幕切换、控制器、事件泵、Battle.net/对话框静态模型。
- `prefs`、`audio`：偏好值和音频槽位/后端契约。

### 3.3 会话、输入和游戏模型

- `game_session`：地图装载结果、会话元数据、Glue 相位、命令提交、退出路径；自主 headless 推进上限仍是 `WaitWorld`。
- `game_input`、`camstate`、`netcmd`：输入事件、镜头状态和单位操作命令的结构化模型。
- `script_runtime`、`jass`：JASS 文件扫描、native 查询和最小调用记录；完整 VM/触发器执行仍是未完成面。
- `hudframes`、`game_hud`：HUD 帧绑定、快照到 DrawList 的发射；`game_hud` 受 `render` feature 控制。
- `live_state`：外部观测进入 Live 的显式门，禁止用模型自身状态冒充原版运行期事实。

仓库还包含 `worldstart`、`worldclock`、`world_events`、`session_runtime`、`world_runtime` 和 `tick_runtime` 等世界推进模型文件。它们目前主要由专项测试和宿主接缝消费；尚未接入完整的真实对局模拟，也没有在 `lib.rs` 中作为完整公共运行时面导出。

## 4. 窗口、渲染与运行宿主

### 窗口层

`window` 提供窗口创建契约、Win32 后端、wndproc、输入预过滤、事件泵和 Recording 后端。`win32` feature 打开真实 Win32 FFI；默认测试可使用记录后端验证消息序列。

### 渲染层

`render` 只在 `render` feature 下编译，主要模块如下：

- `params`：偏好和显示真值 → 窗口/surface 参数。
- `shell`：winit `ApplicationHandler`、surface 生命周期和事件循环。
- `adapter`：优先选择 CPU/WARP 软件适配器以获得确定性测试。
- `frameui`：FrameTree/DrawList/布局后的 UI 几何。
- `gpu_ui`、`quad`、`texture`：wgpu 顶点/索引缓冲、纹理上传、采样器和 UI quad 绘制。
- `present`：呈现循环状态机。
- `device`：设备初始化、GL/D3D 设备契约和 gamma/初始状态静态模型。
- `atlas`：`fontraster` 开启时的字形图集和文本 quad 发射。

`wgpu` 是重建侧的当前 GPU 后端。原版证据中的 Game.dll 渲染导入面仍以 OpenGL 为主要锚点，两者属于“原版行为证据”和“重建侧实现后端”两个不同层次。

### 运行宿主与入口

`runtime_host` 负责把菜单 Play 边沿、地图装载、`GameSession`、HUD DrawList、离屏呈现和退出返回串成结构级生命周期；它保留 `WorldRuntime`/`TickConsumer` 接缝，但不声称实现完整世界模拟。

当前可执行预览入口是 `menu_preview`，要求 `render + fontraster`，用于主菜单/首帧内容的预览和确定性验证。它不是最终完整客户端入口。

## 5. 验证工具链

`harness` 提供场景 schema、计划、事件/指标 diff 和渲染 runner 接口；`harness-render` 增加帧哈希消费面。`war3-recorder` 在 Windows 原版侧通过 SendInput/PostMessage、DXGI Desktop Duplication 和 WASAPI loopback 生成哈希事实流。它不注入 DLL、不参与成品运行，也不把原始媒体提交到仓库。

测试按证据 ID 拆分为大量 `crates/war3/tests/*` 集成测试。常用门禁是：

```text
./war3rs.ps1 test
./war3rs.ps1 build
```

涉及渲染的测试需要 `render` feature；涉及真实字体栅格化的测试还需要 `fontraster`。GPU 适配器不可用、真机运行期和原版动态采集属于环境或他机验证边界，不能由 headless 测试结果替代。

## 6. 关键数据流

### 菜单到呈现

```text
偏好/安装根
  → MPQ 覆盖序与 FDF/字体/BLP 资源
  → Glue 屏幕与 FrameTree
  → FrameUI DrawList
  → GpuUiRenderer / FramePipeline
  → wgpu surface 或离屏纹理
```

### Play 到 HUD 首帧

```text
Glue Play 请求
  → LoadSession / mapload
  → GameSession
  → HudRuntime::bind
  → HudSnapshot
  → FrameTree/ConsoleUI 发射
  → DrawList
  → 离屏或窗口呈现
```

任何未闭合的证据面都应通过 `Pending`、`Unsupported` 或结构化错误暴露，不能由上层静默补默认行为。

## 7. 当前边界

当前架构已经具备解析、UI 数据模型、菜单/会话纵向链和 wgpu 呈现切片，但仍不是完整 War3 客户端。完整世界模拟、完整 JASS VM、全部 UI/交互分支、原版运行期一致性、网络服务端和最终成品入口仍属于后续证据驱动工作。
