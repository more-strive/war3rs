# war3rs

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

以原版 war3.exe 为唯一目标从零开发：完整还原功能、UI、操作及全部细节，客户端验收后再考虑服务端。只使用 REA 和原始文件解析数据，不使用视觉模型。

## 当前状态

当前处于 **P1 前端实装与 P2 本地对局链路整合阶段，尚不可完整游玩**。已有资源解析、窗口输入、渲染、菜单、地图装载、世界帧驱动与脚本执行等模块及程序入口；局部实现与工程测试通过不代表完整客户端已还原或已通过原版一致性验收——**目前没有任何功能面通过原版一致性验收**。

菜单像素面尚未还原：当前预览包的背景、文字和布局不具备原版一致性保证。

当前实现与边界：

- **基础设施**：已实现 MPQ 读取与多种压缩解码、FDF 解析与帧树、字体与贴图处理、窗口输入及渲染等模块。
- **启动与菜单**：`game_client`（`--map` 缺席）与 `menu_preview` 共用 `war3::menuflow`：启动直达主菜单，含 15 屏支持域装配、完整键鼠链、背景模型、音频编排、弹窗模态门、设置偏好持久化；Credits 等其余屏仍待消费，Battle.net 连接链与网络态消息映射归 P3。
- **本地对局**：地图装载、世界入口、FrameDriver、HUD、JASS 编译/执行链已有实现，寻路内核已落码；运动、攻击、生产、采集、迷雾、技能/订单、录像回放等子系统部分落码。真实地图的完整对局生命周期、地形/模型/相机整合与对局画面呈现仍未闭合。
- **真实地图停点**：melee 双图（(2)BootyBay.w3m、(4)LostTemple.w3m）headless e2e 在库——三文件编译→`config`/`main`→200 帧驱动（开跑站为显式注入，不含渲染与墙钟）。完整对局生命周期与画面呈现仍未闭合，不能据此宣称真实地图可开局游玩。

## 日常命令

日常入口为测试、编译、成品打包；另有里程碑预览打包。Windows 用 PowerShell、macOS/Linux 用 shell（两者命令行为对应）：

```powershell
./war3rs.ps1 test
./war3rs.ps1 build
./war3rs.ps1 package
./war3rs.ps1 package-milestone
```

```bash
./war3rs.sh test
./war3rs.sh build
./war3rs.sh package
./war3rs.sh package-milestone
```

`war3rs.sh` 依赖执行位；新 clone 后首次使用先 `chmod +x war3rs.sh`（或以 `sh war3rs.sh` 调用）。

- `test` 执行工作区测试（`war3` 在 `render + harness` 下编译，并运行 `harness` 门后用例），`build` 编译工作区 release 产物。`fontraster`、`win32`、`harness-render` 不在默认验证范围内（定义见 [Cargo.toml](crates/war3/Cargo.toml)）。测试与编译通过不能代表原版一致性验收。
- `package` 在 P4 成品验收前明确拒绝出包。
- `package-milestone` 仅生成 `dist/game-client/` 下的跨相位客户端（`game_client.exe`，特性 `render fontraster win32`，菜单相位→装载→世界入口）与自述清单，范围为“跨相位客户端·非成品”，首次生成后需再次运行核对产物哈希。

## 程序入口

- `game_client`：菜单与地图/世界装配。缺省窗口模式运行且常开——无帧数/时长预算，直到手动关闭（`--frames`/`--ms` 缺省即无限制，`0` 同义）；`--headless` 须配 `--frames <n>`/`--ms <n>` 或输入脚本 `close` 才会终止，可无头短跑冒烟。
- `war3_game`：无头帧驱动。
- `menu_preview`：主菜单预览，需 `render` + `fontraster`；`menu_preview.exe` 仍可直接 `cargo build` 取用。

这些入口仍处开发与验证阶段。

## 资产

成品与预览包均不分发原版二进制或资产；运行依赖符合基准身份的原版安装资源。开发语料位于本机 `testdata/`，不入库、不随包分发，身份与资源覆盖规则见 [证据索引](docs/EVIDENCE.md)和 [立项资产策略](docs/PROJECT.md)。

## 文档

- 开发入口：[AGENTS.md](AGENTS.md)；立项：[docs/PROJECT.md](docs/PROJECT.md)
- 验收裁决（唯一裁决源）：[docs/ACCEPTANCE.md](docs/ACCEPTANCE.md)
- 架构现状与优化候选：[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)、[docs/ARCHITECTURE_OPTIMIZATION.md](docs/ARCHITECTURE_OPTIMIZATION.md)
- 进度与未决项：以[页面/行为矩阵](docs/matrix.md)、[开发轨道](docs/TRACKS.md)及对应证据详情为准
- 证据索引：[docs/EVIDENCE.md](docs/EVIDENCE.md)（条目详情 [docs/evidence/](docs/evidence/)）；证据库（REA 原始输出/解析产物，git 管理）：[evidence/](evidence/README.md)
- 逐轮实况：以[开发轨道](docs/TRACKS.md)「台账末节索引」所指四本台账末节为准——[菜单对拍台账](.zcode/plans/menu-parity-ledger.md)、[对局玩法台账](.zcode/plans/battle-parity-ledger.md)、[世界场景渲染台账](.zcode/plans/worldrender-parity-ledger.md)、[音频资产台账](.zcode/plans/audio-asset-ledger.md)；菜单基线审计见 [菜单失真审计](.zcode/plans/menu-fidelity-audit-20261118.md)

多窗口并行开发共享同一工作树：每窗只提交自己完成且已验证的改动，禁止跨窗口提交；提交走 `python -I scripts/window_stage.py commit`（临时 index），提交后以 `git show --stat` 核对清单，纪律见 [docs/COLLABORATION.md](docs/COLLABORATION.md)。

## 许可证

本项目以 [MIT 许可证](LICENSE) 开源（SPDX 标识：`MIT`），许可证全文见仓库根目录的 [LICENSE](LICENSE)。
