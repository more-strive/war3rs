# war3rs

以原版 war3.exe 为唯一目标从零开发：完整还原功能、UI、操作及全部细节，客户端验收后再考虑服务端。只使用 REA 和原始文件解析数据，不使用视觉模型。

当前处于 **P1 前端实装与 P2 本地对局链路整合阶段，尚不可完整游玩**（2026-11-26 状态快照；逐轮实况以[开发轨道](docs/TRACKS.md)「台账末节索引」所指四本台账末节为准）。已有资源解析、窗口输入、渲染、菜单、地图装载、世界帧驱动与脚本执行等模块及程序入口；局部实现与工程测试通过不代表完整客户端已还原或已通过原版一致性验收——**目前没有任何功能面通过原版一致性验收**（菜单像素面以用户 2026-11-27 目测第 58 轮包「还是有差距」为准）。

当前实现与边界：

- 基础设施：已实现 MPQ 读取与多种压缩解码、FDF 解析与帧树、字体与贴图处理、窗口输入及渲染等模块。
- 启动与菜单：`game_client`（`--map` 缺席）与 `menu_preview` 共用 `war3::menuflow` 统一实现（2026-11-18 起）：boot 直达 MainMenu（菜单台账第 50 轮 A4 运行期实证消费，e82b631e；Title 屏支持与覆写门保留）、15 屏支持域装配、完整键鼠链（命中/焦点/激活/切屏/退出链）、Title/MM 背景模型、音频编排、弹窗模态门、设置偏好持久化（Options OK→注册表写集）；单人五模式屏定时器回投（E-0270）、LAN 入口链（E-0271）与装载原语（E-0273）的静态触发链已定谳并部分消费；Credits 等其余 C 类屏仍待消费，Battle.net 连接链与网络态消息映射归 P3（结构化登记不猜）。
- 菜单像素面尚未还原：菜单模型几何提交与材质透明、动画求值、逐帧字体选择已有消费落码（序列时钟契约时间面已落码，E-0302，第 55 轮），但与原版参考图仍有确定性差距（按钮列位置与亮度同级；混合档规则已于第 53 轮按 E-0303 契约 4/7/8 落码）。主菜单 3D 背景一项已推进十余轮（菜单台账第 39–55 节）：aspect 修正落码并复验生效（第 40 轮）；up 源域、基 B、相机基对与相机相位四候选均判非根因（第 41/42 轮，E-0295 增补注记六/七）；第 44 轮天空根因定谳并落码（GEOA 可见度门＋通道序勘误＋near=331），按预登记规则判「部分达标」；第 45–48 轮亮度链取证（E-0303）与静态色施加落码；第 49/50 轮批次 A 运行期探针班与 boot 直达消费；残差·取证窗（第 51 节，E-0303 增补⑦–⑩）定谳当前残差=背景模型加色部件的混合档；第 52 轮加色档与层 alpha 取证定稿（E-0303 增补⑪–⑮：设备混合档 fmt=M(filter_mode)、LAYS 层 alpha 进帧字节、逐部件渲染态），第 53 轮消费落码。第 54 轮同口径读数（本机 Intel Arc，10 帧；参考值=台账在档）：上带三格 luma 88.8/95.6/71.9（参考 135/173/141）、中行首格 RGB (90,97,111)（参考 153,153,176）、全帧均 (72,76,90)（参考 103,107,127）、bright 17,750–17,764（参考 238,508）；相对第 44/48 轮代码包：上方中部暗区消除（上带中格 27→96）、全帧均 +7–12%，bright −24%（减量在中带列1 与底带四格，是否为原版应有未判）。第 55 轮序列时钟契约落码后首帧读数不变且 10 帧逐位相同（首帧 dt=0，首帧 dump 在默认路径上确定）；菜单打开约 0.67s 后角层 Death 序列播完，钉相位实测左下角格 luma 86→110、全帧均 (75.0,79.4,93.1)（原版应有与否待对拍）。用户 2026-11-27 目测第 58 轮包（源提交 3427e040；落码后读数见菜单台账第 58 节）：「还是有差距」（上次=2026-11-25 第 44/48 轮包「与 war3 还是有差距」、2026-11-22「还是不对」）。第 63 轮（2026-11-28，M2 写码窗）把第 59／61／62 轮取证闭证的五项落进菜单渲染路径（源提交 a0fe6bdf）：同口径读数上带与中行首格不变，全帧均 (83.5,88.9,103.2)→(74.1,81.0,97.0)（对参考 1.22×→1.38×）、bright 25,118→18,065（面占比对参考 2.0×→2.8×），首帧变化全在底带四格；新包目测回执未到；Title 屏装配面、Logo 落屏与 Options 面板真矩形沿留。当前预览包的背景、文字和布局不具备原版一致性保证。基线审计见 [菜单失真审计](.zcode/plans/menu-fidelity-audit-20261118.md)，逐轮实况见[菜单对拍台账](.zcode/plans/menu-parity-ledger.md)。
- 本地对局：地图装载、世界入口、FrameDriver、HUD、JASS 编译/执行链已有实现；运动执行、攻击、生产、采集、迷雾、录像回放等子系统部分落码，melee 116 名 native 武装审计归零（E-0278）。真实地图的完整对局生命周期、寻路（E-0261 调用面穷尽级负结论）、地形/模型/相机整合与对局画面呈现仍未闭合（世界场景 W3 进行中）。
- 当前真实地图停点：melee 双图（(2)BootyBay.w3m、(4)LostTemple.w3m）headless e2e 在库——三文件编译→`config`/`main`（完成码 1）→开跑站→200 帧驱动，2.0s 补检定时器真 fire 且动作环全通无拒面，双跑 digest 全等（`melee_parity_e2e_b8`；对局台账 R8/R15）；开跑站为显式注入（E-0231 触发源未证），digest 只覆盖引擎可观察面、不含渲染与墙钟。DotA v6.83d 为非 melee 剧本，仅按实记录停点确定性（env 门控，不入常规套件预算）。完整对局生命周期与画面呈现仍未闭合，不能据此宣称真实地图可开局游玩。

进度与未决项以 [页面/行为矩阵](docs/matrix.md)、[开发轨道](docs/TRACKS.md)及对应证据详情为准；对局链逐轮实况见[对局玩法台账](.zcode/plans/battle-parity-ledger.md)（脚本接线起点=[2026-11-17 任务记录](.zcode/plans/ev-script-bootstrap-20261117.md)），世界场景与音频资产分别见[世界场景渲染台账](.zcode/plans/worldrender-parity-ledger.md)与[音频资产台账](.zcode/plans/audio-asset-ledger.md)。

开发入口：[AGENTS.md](AGENTS.md)；立项：[docs/PROJECT.md](docs/PROJECT.md)；证据索引：[docs/EVIDENCE.md](docs/EVIDENCE.md)（条目详情 [docs/evidence/](docs/evidence/)）；多窗提交纪律：[docs/COLLABORATION.md](docs/COLLABORATION.md)；证据库（REA 原始输出/解析产物，git 管理）：[evidence/](evidence/README.md)。

多窗口并行开发共享同一工作树：每窗只提交自己完成且已验证的改动，禁止跨窗口提交；提交走 `python -I scripts/window_stage.py commit`（临时 index），提交后以 `git show --stat` 核对清单，纪律见 [docs/COLLABORATION.md](docs/COLLABORATION.md)。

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
