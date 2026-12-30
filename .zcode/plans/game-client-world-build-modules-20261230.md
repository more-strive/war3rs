# 对局世界装配拆分

## 认领与复用

- 基点 `e3e48a736`，认领 O-2 的 `crates/war3/src/bin/game_client/world_build.rs` 及架构、审计台账对应登记。地形面（阶段 2–5）、场景域和世界场景（阶段 6–7）及内联测试迁入子模块。状态机、会话预检、HUD 绑定、脚本引导和启动阶段留在入口文件。音频静音带测试直接读取第 9 阶段源文件，原路径继续有效。
- 已查 `docs/CONVENTIONS.md` 和调用点。迁移继续使用 `render::game_frame::TerrainFace::from_map_file`、`AssetFlow::open_terrain`、`objdb::EffectChain`、`WorldScene` 和 `game_client::terrain` 的桥面构建函数；继续从同一测试模块接入 `menu_sale.rs`、`local_ready_tests.rs` 和 `tests/common/dota_identity.rs`。

## 证据与验收

- E-0001 安装身份已核对。War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。地形与场景沿用原代码中的 E-0212/E-0235/E-0298/E-0300 资源路径和装配顺序。保留 E-0211/E-0231/E-0279/E-0338/E-0342/E-0344 的引导、静音带、时间片和装载完成接线。无新增资源和 REA 依赖。
- 逐段对照基点并保留 `WorldAssemblyStepper::step`、`WorldLaunch`、`launch_world` 的现有调用路径和测试模块路径。定向覆盖三图两入口、DotA 场景和酒馆、入口错误、静音带、地形审计与默认、`fontraster` 配置编译。真实窗口交互及原版运行期验证沿留。

## 实现与验证结果

- 入口从 1794 行降至 820 行。阶段 2–5 迁入 `world_build/terrain_faces.rs`（219 行），阶段 6–7 迁入 `world_build/scene.rs`（215 行），内联测试迁入 `world_build/tests.rs`（587 行）。第 9 阶段静音带和世界启动站序仍由入口文件承载。
- 对照基点 Git blob 核验迁移后的四个文件。按模块声明、阶段方法可见性、导入及包含路径的预期变化生成对照件，格式化后逐字节对照通过。阶段分派、函数体、证据注记、测试字面量和加载顺序均与基点一致。触及文件的 `rustfmt --check` 通过。
- `cargo check --offline -p war3 --bin game_client` 与带 `--features fontraster` 的同一检查均通过。默认配置 12 条、`fontraster` 配置 3 条警告，未增加既有警告。场景阶段对 UnitUI 的两次读取按原装配行为保留。
- 设置 `WAR3_REQUIRE_DOTA_CORPUS=1` 后运行 `cargo test --offline -p war3 --bin game_client -- world_build::tests`，14 通过、0 失败、0 忽略。覆盖三图两入口、酒馆交易、世界场景显示序列和本地时钟。
- 同一语料门下运行 `cargo test --offline -p war3 --test game_client_entry --test game_client_dota_entry_e0211 --test audio_silence_band_e0279_r82 --test render_terrain_model_load --no-fail-fast -- --show-output`，四套件分别为 8、3、9、5 通过，均为 0 失败、0 忽略，输出无 `SKIP_ENV`。
- 日志及核对脚本位于 `.local/game-client-world-build-modules-20261230/`。全量未跑（多窗口令）。真实窗口交互及原版运行期未验证，本轮无新增待取证项。
