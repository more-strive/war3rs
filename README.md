# war3rs

以原版 war3.exe 为唯一目标从零开发：完整还原功能、UI、操作及全部细节，客户端验收后再考虑服务端。只使用 REA 和原始文件解析数据，不使用视觉模型。

当前处于 **P1 前端实装与 P2 本地对局链路整合阶段，尚不可完整游玩**（2026-11-17 状态快照）。已有资源解析、窗口输入、渲染、菜单、地图装载、世界帧驱动与脚本执行等模块及程序入口；局部实现与工程测试通过不代表完整客户端已还原或已通过原版一致性验收。

当前实现与边界：

- 基础设施：已实现 MPQ 读取与多种压缩解码、FDF 解析与帧树、字体与贴图处理、窗口输入及渲染等模块。
- 启动与菜单：`game_client`（`--map` 缺席）与 `menu_preview` 共用 `war3::menuflow` 统一实现（2026-11-18 起）：boot→Title→MainMenu 纵向、15 屏支持域装配、完整键鼠链（命中/焦点/激活/切屏/退出链）、Title/MM 背景模型、音频编排、弹窗模态门、设置偏好持久化（Options OK→注册表写集）；单人五模式屏/局域网/Battle.net/Credits 的自然进入受证据阻塞（case 触发链未证，结构化登记不猜）。
- 菜单外观尚未还原：TopLeft/TopRight/Logo 等模型层、逐帧字体选择、材质透明与动画求值仍有缺口；背景文件图元到设备枚举的映射待证。当前预览包的背景、文字和布局不具备原版一致性保证，详见 [菜单失真审计](.zcode/plans/menu-fidelity-audit-20261118.md)。
- 本地对局：地图装载、世界入口、FrameDriver、HUD、JASS 编译/执行链已有实现，伤害与死亡等子系统部分落码。真实地图实体、地形、模型与相机整合、单位移动/寻路及完整对局生命周期仍未闭合。
- 当前真实地图停点：Booty Bay 经生效资源覆盖链完成三份脚本加载、编译及 `config`，`main` 在未初始化槽位检查处受阻；入口返回脚本失败码 8，不进入对局帧循环。最小脚本的 GameTick 触发测试已通过，不能据此宣称真实地图可开局。

进度与未决项以 [页面/行为矩阵](docs/matrix.md)、[开发轨道](docs/TRACKS.md)及对应证据详情为准；当前地图脚本接线与验证记录见 [2026-11-17 任务记录](.zcode/plans/ev-script-bootstrap-20261117.md)。

开发入口：[AGENTS.md](AGENTS.md)；立项：[docs/PROJECT.md](docs/PROJECT.md)；证据索引：[docs/EVIDENCE.md](docs/EVIDENCE.md)（条目详情 [docs/evidence/](docs/evidence/)）；多窗提交纪律：[docs/COLLABORATION.md](docs/COLLABORATION.md)；证据库（REA 原始输出/解析产物，git 管理）：[evidence/](evidence/README.md)。

多窗口并行开发共享同一工作树：每窗只提交自己完成且已验证的改动，禁止跨窗口提交；commit 前以 `git diff --cached --stat` 硬校验暂存清单。

日常入口为测试、编译、成品打包；另有主菜单里程碑预览打包。Windows 用 PowerShell、macOS/Linux 用 shell（两者命令行为对应）：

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

`test` 执行工作区默认 feature 的测试，`build` 编译工作区 release 产物；默认启用 `render`，`fontraster`、`win32`、`harness` 等可选 feature 不在默认验证范围内（定义见 [Cargo.toml](crates/war3/Cargo.toml)）。测试与编译通过不能代表原版一致性验收。

现有程序入口为 `game_client`（菜单与地图/世界装配）、`war3_game`（无头帧驱动）及 `menu_preview`（主菜单预览，需 `render` + `fontraster`）。这些入口仍处开发与验证阶段。

`package` 在 P4 成品验收前明确拒绝出包；`package-milestone` 仅生成 `dist/menu-preview/` 下的菜单流程预览程序（`menu_preview.exe`，特性 `render fontraster win32`）与自述清单，范围为“主菜单预览·非成品”，首次生成后需再次运行核对产物哈希。预览程序缺省不限运行预算（窗口交互直到关闭），鼠标可直接操作主菜单/设置等已接线页面。

成品与预览包均不分发原版二进制或资产；运行依赖符合基准身份的原版安装资源。开发语料位于本机 `testdata/`，不入库、不随包分发，身份与资源覆盖规则见 [证据索引](docs/EVIDENCE.md)和 [立项资产策略](docs/PROJECT.md)。
