# DotA 防御塔与地形结合处渲染不一致（2026-12-23）

## 目标

定位并修复对局中世界模型（DotA 防御塔等）与地形的遮挡/深度结合不一致，使世界模型层继承地形深度缓冲并保留更近模型可见性。

## 证据与输入

- 目标 `Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（既有 E-0268 取证目标）。
- **E-0268 面⑤**：帧清体 `FUN_6f0f0a90` 做 `glClear(0x4100)=GL_COLOR|GL_DEPTH`，仅在帧开端清屏一次；地形、模型、水面、叠层共享同一 GL 深度缓冲。
- **E-0268 面②**：世界渲染 pass 分派 `FUN_6f76f060` 的 case0=地形（`FUN_6f771060` + `FUN_6f736980` 四段序），地形绘制与模型绘制之间无深度清屏。
- **E-0249**：`world_models` 槽要求跨渲染器深度交互。
- **E-0300 增补**：地面 geoset 块级槽 z=full_z（不含 +2.0）；覆盖层 +2.0 / 地面 cell +2.5 属其他路径，本刀不改。
- 排查记录：DotA 防御塔创建点解析均落在平地且无悬崖旗；`TerrainZModel.sample` 与地形 geoset 高度在塔点一致，排除塔点高度误差。

## 根因（代码面）

`crates/war3/src/render/frame3d/encode.rs` 的 `war3-frame3d-worldmodels-pass` 在绘制世界模型前对深度附件使用 `wgpu::LoadOp::Clear(1.0)`，而 pass1 地形（`TerrainLayer::Geoset`）以 `Clear(1.0)+Store` 写入真实地形深度；世界模型 pass 二次清深度使世界模型完全不与地形做深度测试，导致防御塔等模型与地形结合处穿透/遮挡关系与原版不一致。

## 改动范围

- `crates/war3/src/render/frame3d/encode.rs`：`worldmodels-pass` 深度附件 `LoadOp::Clear(1.0)` → `LoadOp::Load`，并补 E-0268 面②/面⑤注释；颜色 `Load`/`Store`、深度 store 条件（`has_splat_gpu` 时 `Store`，否则 `Discard`）与既有渲染器发射序不变。
- `crates/war3/src/render/frame3d.rs`：模块文档 pass2 段说明世界模型层继承 pass1 地形深度（`Load`，无地形时 pass1 仍清为 1.0）。
- `crates/war3/tests/render_terrain_geoset_e0300.rs`：新增 `compose_and_read_world` / `compose_and_read_full` 辅助与定向测试 `world_models_share_terrain_depth_e0268`。合成 7×7 格 geoset（地形深度 0.625）+ 单纹理世界模型：模型深度 0.675（在后）时除特殊格空洞外全帧等于 terrain-only；模型深度 0.575（在前）时中心像素与 model-only 一致且与 terrain-only 差分。
- `docs/evidence/e0268.md`：追加「深度缓冲消费（2026-12-23）」注记（仅消费面，零新 E-ID）。
- 本刀零新 REA job；未启动/附加 `War3.exe`；未使用视觉模型或截图判读。

## 验证（定向；全量未跑（多窗口令））

- `cargo check -p war3 --lib --bin game_client`：通过（仅既有 warning）。
- `cargo test -p war3 --test render_terrain_geoset_e0300 world_models_share_terrain_depth_e0268 -- --nocapture`：1 passed；0 failed；`GEOSET-REPRO worldmodels-terrain-depth 56x56 occluded_sha=64c3ac5aadfd7be7496dd60f979d4ede389200a42383b6374172ffeedcdcf3e8 front_sha=2a1523415e5aeb54a37ef6ac975c5a1c16f9a90da9ea78f9cca0f26de1eea837`。
- 反证自检：临时把 `encode.rs` 改回 `LoadOp::Clear(1.0)` 后同测试失败于「地形须遮挡其后世界模型 (0,0)」（0 passed; 1 failed），随后恢复 `LoadOp::Load` 并复跑通过，确认该测试锁住回归。
- `cargo test -p war3 --test render_terrain_geoset_e0300`：12 passed；0 failed。
- `cargo test -p war3 --test render_splat_gpu_e0300`：5 passed；0 failed。
- `cargo test -p war3 --test render_frame3d`：14 passed；0 failed。
- `cargo test -p war3 --test world_scene_e0249`：默认 `TEMP` 下 3 passed/3 failed（`临时容器写盘: Os { code: 5, kind: PermissionDenied }`，环境原因）；将 `TEMP/TMP` 指到 `.local/tmp` 后复跑 **6 passed；0 failed**。
- 未跑整树全量（`./war3rs.ps1 test` / `cargo test --workspace`）——多窗口令。

## 未决项

- 防御塔模型本体顶点/纹理/动画面未在本刀核对；本刀只修共享深度缓冲消费面。
- 覆盖层 +2.0 / 地面 cell +2.5 路径未改（需其独立证据闭合）。
- 残留在盘的他窗未跟踪证据文件（`evidence/jobs/job-e0304-...`、`evidence/raw/out-20261222095436-...`）未触碰、未提交。
