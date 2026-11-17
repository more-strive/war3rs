# OpenRealm 与 war3rs 静态对照分析

日期：2026-11-17。目标：比较产品目标、实现架构、当前功能覆盖与参考价值；不改变项目立项或行为实现。

## 分析口径与依赖

- OpenRealm：从 `https://github.com/corepunch/open-realm` 浅克隆到外部临时目录；固定提交 `783594cc8899409c88b2d849cc8cdd8c9469ff82`（提交时间 2026-11-13）。下文远端引用均固定此提交。
- war3rs：读取当前共享工作树，包括其他窗口在途文件；读取时 HEAD 为 `30d9d810`。这是 2026-11-17 的阅读快照，不是冻结树构建验收。
- 入口依赖：AGENTS.md、docs/PROJECT.md、docs/EVIDENCE.md、docs/TRACKS.md、docs/COLLABORATION.md；相关契约 E-0210/0211/0212/0229/0231/0249/0250/0252/0253/0254/0255。仅作状态导航与实现出处引用；本分析不新增原版行为结论。
- 本轮直接计算 testdata/WarcraftIIIFrozenThrone/War3.exe 和 Game.dll 的 SHA-256，与 EVIDENCE 基准一致：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` / `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 验证范围：代码、文档、构建配置静态阅读；没有启动游戏、运行探针、投新 REA job，也没有执行任一项目的测试或构建。上游“可玩”等表述为文档自述，并以源码存在的链路交叉检查，不是本轮实机背书。

## 核心判断

OpenRealm 是以 Warcraft III 为主要可玩目标、同时覆盖 WoW/SC2 的跨平台兼容引擎。war3rs 是以指定 War3.exe、Game.dll 和资源基准为目标，按证据还原完整客户端的项目。

按已接入的玩法系统与发布平台广度看，OpenRealm 更靠前；按“指定原版完整一致”的要求看，不能据其可玩、模块数量或测试数量认定已满足 war3rs 的目标。OpenRealm 自述也是“Playable prototype. Not parity yet.”。

两者都读取原版资产，也都存在原版静态分析和测试。差异在于目标约束、证据准入和运行结构，不能简单归纳成“一个逆向、一个不逆向”。

## 主要差异

| 维度 | OpenRealm | war3rs | 实际影响 |
|---|---|---|---|
| 产品范围 | WC3 为主，WoW、SC2 为其他目标；通用引擎与游戏模块分离 | 指定原版完整客户端；服务端后置 | 上游需要通用抽象，本项目需要原版语义与分支对应 |
| 行为依据 | 原版数据、静态分析、观察测试、公开资料及其他实现并用；局部允许 `BZ_COMPAT_GUESS` | 规范要求 REA 与原始资源解析形成契约；未证行为保持未决 | 上游结果是研究线索，不能直接提升为本项目已证事实 |
| 主架构 | Quake 风格 C 引擎；import/export 函数表；客户端与权威服务端；单机也经过 listen-server loopback | Rust workspace；WorldEntryChain、WorldRuntime、FrameDriver、脚本/命令/事件链直接装配 | 引入上游游戏模块会连带引入其宿主、对象、调度和协议假设 |
| 网络模型 | 自有 `svc_*` / `clc_*` 消息、实体快照/增量、UDP、loopback | 当前有原版命令载荷、记录链、时钟泵等证据化模型；完整网络产品未验收 | 上游网络可用不等于兼容原版战网、局域网协议或录像 |
| UI / HUD | 菜单在客户端 FDF runtime；HUD 由服务端生成 `uiFrame_t`，经 `svc_layout` 下发 | FDF/FrameTree/FrameArena、glue 状态与事件、HUD 世界数据投影、渲染直接消费 | 上游 HUD 不是当前 HUD 的可直接替换件，也不能作为原版内部结构证明 |
| 渲染 | SDL2，OpenGL/GLES，通用 renderer 与 WC3 地形/MDX hooks | winit + wgpu；ADR 要求自有固定管线状态模型承接原版语义；WARP 无头验证 | 适合参考数据组织和边界案例；不宜逐段移植 GL 调用或 shader 即认定一致 |
| 玩法覆盖 | 已有移动/路由/碰撞、攻击、技能、AI、资源、物品、迷雾、战役等代码路径，仍大量部分实现 | 地图/脚本/世界帧/HUD/对象实体等已装配；移动执行、地形与相机等在推进，完整模拟未闭合 | 当前主要差距是可执行玩法与端到端闭环，不能只以“都能读地图/JASS/FDF”判断接近 |
| 存档 | 自有版本化 `W3SV`，序列化其实体池和 JASS 状态；明确不是原版 `.w3z/.w3v` 格式转换 | 立项包括原版载入/保存/录像；现有 save/replay 模块不表示全部兼容完成 | “有保存/载入功能”与“原版文件及行为兼容”应分开验收 |
| 资产 | 不分发零售数据；支持不同 WC3 数据形态和其他游戏格式 | 不分发原版资产；按指定安装身份与覆盖规则取资源；成品不依赖 Game.dll | 资产策略相近，输入身份及兼容范围不同 |
| 工程交付 | Make/C/SDL2、CI、桌面与 iPad 等打包路径、诊断工具/控制台 | Cargo/Rust；test/build/package 入口、里程碑预览；P4 前拒绝正式成品打包 | 上游平台交付广度领先；当前项目以证据和验收阶段约束交付 |

## 三个不能忽略的具体例子

### 1. JASS 注册数量不代表实现数量，更不代表地图兼容率

上游 `games/warcraft-3/jass-native-coverage.md` 记载注册表现有 919 callbacks，同时保留较早的 836 项审计快照：502 implemented、334 clear placeholders。两组数据时点不同，不能据此计算当前支持率。

同一文档明确：`PreloadRefresh` / `PreloadEndEx` 是 no-op 边界，允许脚本继续，但不加载资产；部分可见性 native 仍是 placeholder。这与 war3rs 对未支持 native 结构化报告、保留未决项的准入要求不同。两边都能执行某张图的 main，也不能推出该图触发器、初始单位和所有玩法都正确。

### 2. 上游确实有逆向证据，但分析基准未必相同

上游 `ability-inheritance-binary.md` 登记 demo Game.dll，以及 TFT 1.29.2.9231 的 Warcraft III.exe，包含 SHA-256、RTTI/vtable 和 factory 追踪。与本项目指定 War3.exe / Game.dll 身份不同。

因此 CAbility 类名、父子关系及字段可以帮助定位研究方向；地址、槽位、布局、常量和调用次序均须在本项目基准重核。文档本身也声明静态分析不是完整行为一致性的证明。

### 3. 有意选择的实现策略会产生兼容边界

上游 `g_bot.c` 对若干搜索半径与发现延迟明确标注 `BZ_COMPAT_GUESS`。路径系统有 flow fields、bounded A*、局部避让等工程方案，但这些是其实现组织，不能据此断言原版使用相同主算法。

存档文档的 `W3SV` 是最直接的例子：它能保存自身运行状态，但不因此读取原版存档。这不是上游隐藏的问题，而是本项目评估可复用性时必须保留的边界。

## 当前 war3rs 的真实位置

不能照抄 PROJECT 的初始“空骨架”描述来评价现在。当前已存在 MPQ/压缩、FDF/字体/贴图、菜单、地图与对象数据、JASS 编译执行、世界时钟与命令泵、HUD 和 wgpu 渲染等实现。

也不能把 README 的旧停点当作现状：其仍写 Booty Bay main 被 uninit-slot 门阻断；同日 `ev-script-bootstrap-20261117.md` 的后续记录已说明 null 域修复后，Booty Bay / Plunder Isle main 到完成码 1，帧循环可以进入。这里只引用现有记录，本轮没有重跑。

不过 `dev-p2-melee-world-e0253-20261117.md` 同时指出 melee 初始化触发器未武装，完整实体仓集成与若干 native/随机数/三角函数依赖仍未决。`world_events.rs` 将 unit-movement/pathing 保持 Pending，combat-damage/AI 的该消费者接点仍为 Unsupported。其他模块的局部伤害/死亡实现不能据此被否定，也不能自动视作完整战斗模拟已接通。

当前在途 `render/camview.rs` 还明确区分“已证矩阵装载链”与“域值到基矩阵的工程承载”，后者不是原版公式。因此评价本项目应区分规范要求、实现存在、端到端接通、原版一致性验收四层；证据纪律是目标优势，不是已达到更高运行保真度的证明。

## 可借鉴的顺序

1. **优先借测试场景和依赖清单。** 对照 movement/pathfinding、combat、trigger/timer、hero/item、save/load 的测试目录，提取“哪些输入和边界应取证”。按本项目 E-ID/原版数据重新建立预期，不直接搬用上游期望值。上游生成的替代模型等测试资产不引入本项目原版验收语料。
2. **以玩法子系统作漏项检查。** 对照技能生命周期、资源采集、建造/训练、迷雾、AI、物品与战役切图，发现当前矩阵未列出的行为面，再走查库和取证循环。本分析不替这些行为登记已证。
3. **对照解析边界。** MPQ、MDX、SLK、FDF、W3M/W3X 的版本分支与异常输入可用于查漏；原版资源的覆盖顺序、字段转换、错误处理仍由本项目基准确定。
4. **参考工程边界与诊断。** 保持模拟、呈现、资源、输入/命令的职责明确；借鉴可审计帧输出和回归组织。沿用当前 FrameDriver/WorldRuntime，不为“架构统一”先迁入权威服务端。
5. **平台打包后置参考。** CI 及跨平台发行流程有价值，但不应抢占当前本地对局闭环的优先级。

若考虑直接复用代码，上游顶层 MIT 允许修改和使用，需保留版权与许可；具体 vendored 依赖单独核许可。C 代码跨 Rust FFI 的成本不止语法转换，还包括内存所有权、实体句柄、全局状态、服务端宿主接口、协议与更新时序。对当前目标，整体接管或整体翻译都会扩大重新取证和验收范围。

建议把 OpenRealm 定位为旁证目录、测试场景来源及工程参考，继续沿 war3rs 现有证据和客户端主链推进。以“尽快获得更广的可玩原型”为目标时，上游更接近；以当前立项的“指定原版完整一致”为目标时，不能用换底座替代剩余取证与实现。

## 主要引用

远端固定提交：

- [README](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/README.md)
- [WC3 状态与边界](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/docs/games/warcraft-3/readme.md)
- [架构](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/ARCHITECTURE.md)
- [JASS 覆盖与占位边界](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/games/warcraft-3/jass-native-coverage.md)
- [能力继承二进制证据](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/docs/games/warcraft-3/ability-inheritance-binary.md)
- [AI 推测常量](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/games/warcraft-3/game/g_bot.c#L11)
- [寻路组织](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/docs/games/warcraft-3/pathfinding.md)
- [保存与载入](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/docs/games/warcraft-3/save-load.md)
- [HUD 写入](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/games/warcraft-3/game/hud/hud.c)
- [依赖许可与组织](https://github.com/corepunch/open-realm/blob/783594cc8899409c88b2d849cc8cdd8c9469ff82/docs/vendored-dependencies.md)

本地关键位置：`docs/PROJECT.md`、`docs/adr/0002-fixed-pipeline-wgpu.md`、`crates/war3/Cargo.toml`、`crates/war3/src/world_events.rs`、`crates/war3/src/world_entry.rs`、`crates/war3/src/world_runtime.rs`、`crates/war3/src/world_order.rs`、`crates/war3/src/game_hud/context.rs`、`crates/war3/src/game_hud/backdrop.rs`、`crates/war3/src/render/camview.rs`、`.zcode/plans/ev-script-bootstrap-20261117.md`、`.zcode/plans/dev-p2-melee-world-e0253-20261117.md`。

## 未决项与本轮产物

- 未实机比较性能、帧输出、操作手感、特定地图可玩性或原版协议兼容；不提供完成度百分比。
- 共享工作树其他窗口仍在修改；正文描述为阅读时点快照，后续应按新任务记录与源码更新。
- 实现范围：只新增本分析记录及仓库外的对照 canvas，不修改业务代码、共享证据索引或其他窗口文件，不提交。
- 验证结果：目标二进制 SHA-256 两项相符；远端 commit、关键声明及源码接点交叉核对。未执行 `war3rs.ps1 test/build`，不新增任何测试通过声明。
