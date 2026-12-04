# game_client 入口模块拆分

目标是按职责缩小 `crates/war3/src/bin/game_client/main.rs`。涉及 CLI、宿主钩子、共享帧记账和 HUD 纹理缓存、无头呈现、窗口呈现、地形装配。组合根继续负责菜单与对局分派、安装根校验及世界入口装配。

基准 `War3.exe` 和 `Game.dll` 的本机 SHA-256 已与 `docs/EVIDENCE.md` 核对一致。沿用 E-0005、E-0094、E-0139、E-0174、E-0209、E-0218、E-0231、E-0252、E-0300 和 E-0330 的既有输入和输出契约。REA 及 MPQ 输入依赖沿用原档，新增依赖为零。地形呈现及世界入口未决项沿用对应证据档。

验收通过现有测试覆盖 CLI 参数和诊断输入、菜单与对局分派、无头帧序和渲染、JASS 装载和 AI 脚本来源。拆分前后保留调用次序、结构化输出和退出码。

拆分后 `main.rs` 从 3026 行降至 956 行，新增 `cli`、`client_host`、`frame_run`、`headless`、`windowed`、`terrain` 六个模块。逐段核对原始逻辑与移动后代码，差异限于模块边界所需的导入、可见性及格式。`tick_exec.rs` 已安排为独立批次，见 `parallel-development-prompts-20261204b.md`。

`./war3rs.ps1 test` 中 `game_client` 单元测试及 AI、入口、菜单、鼠标、脚本五个集成套件共 52 项通过。全量执行在 `menu_panel_alpha_fix_e0307` 停止，离屏测试部件 13 实测 4331 像素，期望 4446。该测试直接调用库渲染器。手动执行同一轮生成的测试二进制补跑地形 Geoset 6 项、地形 GPU 4 项及世界入口脚本 8 项，全部通过。日志保存在 `.local/game-client-modules-20261204/`。
