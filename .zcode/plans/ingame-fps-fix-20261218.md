# INGAME-FPS-FIX 任务记录（2026-12-18）

## 目标
用户报「进入游戏后 FPS 只有 20 几」：分析写入 `docs/INGAME_FPS_ANALYSIS.md`，解释原版为何不明显／是否取证遗漏，并按优先级修复；profiling 日志与脚本入仓。

## 证据与资源依赖
- 原版静态证据复用：E-0223（`FUN_6f197450` 纹理注册表缓存：`FUN_6f194270` 查→`FUN_6f194830` 插→`FUN_6f1974f0` 洋红兜底）、E-0183（皮肤路径解析）、E-0268/E-0300（`FUN_6f721b70` 逐帧重建 `ctx+0x110/0x114` 可见块表；地面/悬崖/水体 pass 按表迭代；块 AABB/包围球读点）、E-0326/E-0332（PRE2 宿主与两态深度/实例段顺序）、E-0012/E-0313/E-0333（呈现与统计链）。
- 本机 profiling 基线：提交 `388b8488` 发布包含 `evidence/profiling/ingame-fps-analysis/logs/`；profiling 插桩 diff 与脚本见同目录 `scripts/`。
- 零新 REA job；未启动/附加原版 `War3.exe`；未做原版帧率对拍；无视觉判读。

## 实现
- **HUD 纹理在场核验缓存**（`game_hud.rs`、`game_hud/bind.rs`、`game_hud/first_frame.rs`）：`HudRuntime` 增 `texture_presence: HashMap<String, TexturePresence>`（`Direct`/`Resolved(String)`/`Missing`）与 `texture_verify_reads: u64`；首次核验走原覆盖序直查＋`skins` 回落链并记录，后续同路径命中缓存；保留 `skins_resolved`/`missing_textures` 与重映射语义。`game_hud_render_e0209.rs` 增缓存读档次数断言。
- **世界模型实例化发射**（`render/model3d.rs`、`model3d/pipeline.rs`、`model3d/draw.rs`）：新增 `vs_instanced` 入口、`WORLD_VERTEX_ATTRS`/`WORLD_INSTANCE_ATTRS`（实例槽 1 步进 256B，location 3–6 每实例 MVP）、`instanced_pipelines`；实例 uniform 缓冲加 `VERTEX` 用法；无姿态实例按渲染器/部件一次 `draw_indexed(range, 0, 0..count)`；有姿态实例保留原动态偏移单实例路径与 `render_frame_posed`；菜单路径不变。
- **地形发射状态去重**（`render/terrain_geoset_gpu.rs`）：`draw_range` 视图绑定组段首一次绑定，管线/纹理绑定仅在变化时重设；发射序与绘制参数不变。
- **姿态层优化**（`render/world_scene.rs`、`render/world_scene/pose.rs`）：新增 `WorldScene::drawable_model_at(instance)`；`UnitPoseLayer::step` 遍历本帧 `face.units` 经 `instance_of`＋`drawable_model_at` 定位可绘实例并去重，不再扫 4,932 条可绘清单；无脚本单位短路；`pose_refs` 在 `poses` 为空时返回空表，走普通 `render_frame`。
- **文档与归档**：`docs/INGAME_FPS_ANALYSIS.md` 增原版对照、已实施修复、待办与验证边界；`evidence/profiling/ingame-fps-analysis/` 入仓脚本/日志/README（日志 `.log.txt` 因 `.gitignore` 忽略 `*.log`）。

## 验证
- `cargo check -p war3`：主工作树当时被他窗 `audio/category.rs` 中间态 parse 错误阻塞，改在隔离 worktree（`.local/check-wt`，HEAD 3608640d＋本刀 10 文件）跑通，零错误。
- 定向套件（隔离 worktree，`TEMP` 指向仓内 `.local/tmp` 以避本机临时目录写限）：
  - `game_hud_render_e0209` 2/2；
  - `world_scene_e0249` 5/5（含 `gpu_world_models_frame_oracle`）；
  - `battle_unit_anim_integrate_e0332` 12/12（含 `c8_two_segment_instance_order`、`c9_pose_layer_follows_scene_units`）；
  - `render_frame3d` 13/13；`menu_shading_e0304` 10/10；`world_pre2_host_e0326` 8/8；
  - `render_terrain_water_e0300` 11/11；
  - `render_terrain_geoset_e0300` 5/6：`frame3d_geoset_layer_composite_and_overlay_order` 断言 @0,0 失败；把 `terrain_geoset_gpu.rs` 还原为基线后同败，判既有失败、非本刀引入。
- `rustfmt --check`：`render/model3d.rs`、`draw.rs`、`pipeline.rs`、`terrain_geoset_gpu.rs`、`world_scene.rs`、`pose.rs`、`game_hud_render_e0209.rs` CLEAN（`game_hud.rs`/`first_frame.rs` 有既有未格式化行，本刀未整体重排）。
- **全量未跑（多窗口令）**；修复后 release 帧率未复测（不声称修复后 FPS 数值）。

## 沿留
- 世界/地形视域裁剪（E-0268/E-0300 可见块表）、模型动画蒙皮缓存、可见实例 uniform 精简、水体逐槽、粒子上传、场景快照优化。
- 修复后 release profiling 复测。
