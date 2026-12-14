# LOADING-SCREEN-W（菜单台账 R242，2026-12-14）：屏 1 装载屏视觉资产、显隐矩阵与分阶段增量装配帧维持

## 目标

解决用户实测反馈「点击开始游戏之后，游戏倒计时完成后，没有出现 loading 页面直接加载了一个黑窗口就进入了游戏」的既有登记差距（`game_client/phase.rs` 同步阻塞装配无重绘 + `loading_hold.rs` `+0x1e4` 地图装载屏资产输入未接 + 屏 1 `LoadingBackground`/`LoadingBar` 精灵模型与装载文本未接线）：纯消费既有在库证据落码，实现倒计时完成进入屏 1 `CLoading` 即渲染原版地图装载屏背景与进度条、世界装配期间按单线程分阶段增量维持逐帧重绘进度条直至满条交接世界相位。

- 性质：菜单线纯消费写码窗（零新 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）。
- 轮号让号记录：开工实读菜单台账末节 R240（`b9771e25 MENU-W28`）预取 R241；收尾复核 HEAD 前移至 `c4fdfe67`，班中并行窗 `88c52e93 MENU-EV40` 先落库占 R241（零涉 `crates/` 与本窗触及件），按先落库保号、后到让号顺延实取 **R242**。

## 证据 ID（全部查库在案，零重复取证）

- **E-0165（B2 + 增补 MENU-E0165-EV 事实①③）**：`CLoading::slot55`（`FUN_6f2bd430`）经 `FUN_6f76e060` 读地图 `.w3i` 并展开 `war3map.wts` `TRIGSTR_`；`+0x1e4` 门式＝`(w3i+0x448 >= 0 || w3i+0x44c[0] != 0) ? 1 : 0`；自定义路径极性（勘误候选③定谳）`+0x448 < 0` 拷 `+0x44c`、`>= 0` 走编号档名 `FUN_6f701e00`；`LoadingBackground`（`+0x188`）`vt+0xe8` 安装模型；双分支显隐（配合 **E-0177** 极性勘正与双源定案偏移 `LoadingCustomPanel=+0x194`/`LoadingMeleePanel=+0x1a4`）。
- **E-0238（事实①②③⑤⑦ + 增补 MENU-EV3 §L5/L6）**：三段文本预算 `clamp(Σ len * 0.1 + 3.0, <= 300.0)`；`LoadingProgress` 时间片累加→补间显示→满标度换算（满标度 `DAT_6fbe56bc`＝`LoadBar.mdx` 首序列 `Birth` 时长 `26800 - 3333 = 23467` ms）；43 站实测时间片常量 `SLICE_START(0.01)` / `SLICE_MAP(0.25)` / `SLICE_STEP(0.1)` / `SLICE_005(0.05)`。
- **E-0287（增补二 事实⑫）／blight-ev6 G4.c**：`+0x1e4` 地图自带装载屏资产在场旗；`War3Skins.txt` 皮肤键 `LoadingMeleeBackground` 与 `LoadingProgressBar`。
- **E-0304（增补六 事实㊳）／E-0306**：UI 精灵正交投影 `[0, 0.8] × [0, 0.6]`、`z ∈ [500, -500]`（`ortho_e0233` + `ndc_z_unit_range`）。
- **E-0338（G3-4）＋ E-0271④ ＋ E-0341（事实③④）**：世界启动/初始化链内联周期调泵门＝单线程增量帧维持；倒计时完成支切屏 1 与世界交接。
- **E-0046**：未压缩 24/32bpp TGA 解码单源 `crate::tga::decode`（DotA `LoadingScreen.mdx` 4 象限贴图 `LoadingScreenTL/TR/BL/BR.tga`）。

## 资源 / REA 依赖

- 基准二进制哈希（开工 `sha256sum` 实跑一致）：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`: `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`: `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 语料校验：`war3.mpq` / `War3xLocal.mpq` / `War3Patch.mpq`（`Loading.fdf`、`War3Skins.txt`、`LoadBar.mdx`、`Load-Generic.mdx`、`Load-Multiplayer-Random.mdx`）与 `Maps\DotA v6.83d.w3x`（`war3map.w3i`、`LoadingScreen.mdx`、`LoadingScreen{TL,TR,BL,BR}.tga`）。
- 本窗零 REA job，纯消费已落库证据与原始文件解析数据。

## 实现范围

1. **新增 `crates/war3/src/menuflow/loading_visual.rs`**（并在 `crates/war3/src/menuflow.rs` 导出）：
   - `LoadingMapMeta::from_w3i_and_wts`：复用单源 `parse_w3i_info` + `WtsTable`，严格按 E-0165 增补事实③ 求 `+0x1e4` 门、`screen_index`、`custom_screen_path`、三段自定义文本、近战地图名及 E-0238⑦ 预算。
   - `LoadingVisualState::assemble`：地图 MPQ 优先→游戏 MPQ 链读取并解析 `LoadingBackground`（自定义路／近战皮肤键）与 `LoadingBar`（`LoadBar.mdx`）MDX 模型；纹理支持 `.tga`（`crate::tga::decode`）与 `.blp`（`decode_blp_bytes`）双解码；用 `LoadBar.mdx` `Birth` 序列时长 `23467ms` 初始化单源 `LoadingProgress`。
   - `apply_panel_visibility` / `apply_runtime_text`：按 `+0x1e4` 双分支落 `LoadingCustomPanel`/`LoadingMeleePanel` 帧树显隐位，并将文本覆写进 `WidgetRenderOverlay::runtime_text`。
   - `pump_slice` / `step_bar_frame_ms` / `snap_full`：单源驱动 E-0238 进度条补间。
2. **接入 `menuflow/runtime` 与 `menuflow/window`**：
   - `runtime.rs` / `assemble.rs` / `runtime/loading.rs`：新增 `loading_visual`、`loading_map_path_pending`、`loading_visual_epoch`；`enter_loading_screen` 消费地图路径装配视觉资产、写入 `rt.loading_active = custom_present`（兑现 `+0x1e4` 生产输入接线）并应用预算与面板显隐；提供 `pump_loading_progress` / `snap_loading_progress_full`。
   - `runtime/lan.rs` / `runtime/pump.rs`：LAN Host/Client 倒计时完成支及 Skirmish Play 切入屏 1 前写入 `loading_map_path_pending`。
   - `runtime/refresh.rs`：屏 1 (`cur == 1`) 构建自适应 `WidgetRenderOverlay` 并应用装载屏运行期文本覆写。
   - `window.rs` / `window/frame.rs` / `window/handler.rs` / `window/phase.rs`：屏 1 渲染 `LoadingBackground` 与 `LoadingBar`（每帧推进 `Birth` 骨骼缩放轨，`SetPoint BOTTOMLEFT 0.0, 0.0025` 正交偏移），屏 1 不绘制主菜单 3D 背景与角层；`MenuWindowPhase` 暴露 `loading_frames_presented` / `pump_loading_progress` / `snap_loading_progress_full` / `request_redraw`。
3. **单线程分阶段世界装配与增量帧维持（`game_client`）**：
   - `bin/game_client/world_build.rs`：将原同步 `launch_world` 0b–5 段拆为单线程 10 阶段状态机 `WorldAssemblyStepper`（`session` / `hud` / `terrain-overlay` / `water` / `geoset` / `cliff-splat` / `scene-domains` / `world-scene` / `script-bootstrap` / `world-start`），每阶段返回 E-0238 实测时间片常量（总和 `1.0`）；保留 `launch_world` 为同步薄包装（无头／`--map` 路径零变化）。
   - `bin/game_client/phase.rs`：`PhaseApp::advance_menu` 确认装载屏首帧已呈现后逐阶段推进 `WorldAssemblyStepper`，每两阶段间让事件循环重绘并 present 最新进度装载屏，装配完成后推满进度条并确认满条帧呈出后再无缝交接至 `Phase::World`。
4. **新增定向验收套件**：
   - `crates/war3/tests/loading_screen_e0165_e0238_e0338.rs`（5 测：DotA w3i/wts 门与预算、DotA 4×TGA + LoadBar 5×BLP 装配与 23467ms 满标度、近战缺省分支、10 阶段 E-0238 时间片推进与 `snap_full`、WARP 离屏 GPU 实绘非黑铺满 + 0%/50%/100% 进度条增长像素差分）。
   - `crates/war3/src/menuflow/loading_visual.rs` 内嵌 `#[cfg(test)] mod tests`（3 测：DotA 面板显隐矩阵、近战面板翻转与进度、屏 11 倒计时完成端到端切屏 1 + 装载屏资产 + 交接闭环）。

## 未决项与沿留（如实登记）

- `FUN_6f701e00` 预设装载屏编号映射表（`w3i +0x448 >= 0`）未全表取证：命中时落结构化行 `LOADING-PRESET-FALLBACK` 并以 `Load-Generic.mdx` 承载。
- `LoadingText` 折行截断 `FUN_6f2a23d0` 与屏 22 玩家槽带（`CLoadingPlayerSlot`）逐行实渲染及近战路 `MinimapImage` 装配沿留后续消费刀。
- 装载屏拆除条件与真机进度条时序（E-0238 未决⑤ / E-0338 未决8）仍归运行期真机面。
- `crates/war3/tests/death_source_e0263.rs` 编译红为 HEAD 既有对局域他窗欠账（`266cebde`），本窗零触碰。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib`（无 feature）：EXIT=0（12.68s，零告警）
- `cargo check -p war3 --lib --features "render fontraster"`：EXIT=0（25.77s，零告警）
- `cargo check -p war3 --bin game_client --features "render fontraster"`：EXIT=0（1.42s，零告警）
- `cargo test -p war3 --test loading_screen_e0165_e0238_e0338 --features "render"`：**5/5 PASS**（含 WARP 离屏真绘非黑画面 + 0%/50%/100% 进度条像素增长差分；6.97s）
- `cargo test -p war3 --lib --features "render" menuflow::loading_visual`：**3/3 PASS**（含屏 11 倒计时完成端到端闭环；4.20s）
- `cargo test -p war3 --lib --features "render" menuflow::loading_hold`：**3/3 PASS**（3.68s）
- `cargo test -p war3 --lib --features "render" menuflow::window`：**7/7 PASS**（3.78s）
- `cargo test -p war3 --lib --features "render"` (`loading_screen_chain_queue_budget_completion` + `skirmish_play_enters_loading_screen`)：**2/2 PASS**
- `cargo test -p war3 --lib --features "render" menuflow::lan::tests`：**13/13 PASS**（9.12s）
- `cargo test -p war3 --bin game_client --features "render"`：**9/9 PASS**（0.00s）
- 同域外部回归套件：`loadprogress_e0238` **13/13**、`loadchain_e0338` **10/10**、`slot55_loading_e0165` **11/11**、`slot55_loading_band_e0287b` **23/23**、`menu_chatroom_countdown_e0341` **23/23**
- `rustfmt --edition 2021 --check` 触及 15 个 Rust 文件：**15/15 CLEAN**
- 行尾守恒核验：15 件全无 MIXED（`runtime.rs` / `pump.rs` 维持纯 CRLF，其余 13 件纯 LF）；本任务记录纯 LF；三共享档（`e0165.md` / `menu-parity-ledger.md` / `tr-glue.md`）按 HEAD blob 纯 LF BLOBFILE 构造且行级守卫全绿。
