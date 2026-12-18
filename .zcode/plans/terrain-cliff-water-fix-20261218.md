# TERRAIN-CLIFF-WATER-FIX 任务记录（2026-12-18）

## 目标
用户报「游戏里面沟壑好像绘制的不对，水面好像也没有绘制」：修复对局中悬崖/斜坡（沟壑）地形绘制错误与水体不显示。

## 证据与资源依赖
- **特殊格谓词（沟壑根因）**：E-0300 增补十 E（`FUN_6f718400` 块级索引排除特殊格）、增补十一 B（`FUN_6f72d060` 四路谓词全式：`[rec+0xc]&8`／斜坡 4 角字符匹配／4 角层差）；库内 `terrain_cliff_shadow::special_cell` 已逐式落码并有固定向量＋625 随机格测试（`render_terrain_w13_e0300::q2_special_cell_fixed_counterexample_and_625_random`），但产品装配面此前传 `special_cells=&vec![false; cells]`（谓词链未接线）。
- **alpha test（沟壑 parity 补缺）**：`terrain_cliff_glstate`（`FUN_6f0eb230`：blend mode≠0 开 `GL_ALPHA_TEST`＋`glAlphaFunc(GL_GEQUAL 0x206, ALPHAREF[mode]/255)`；`ALPHAREF=[0xff,0xc0,0x4,0x4,0x4,0x4]`）；E-0300 SPLAT-EV 契约 C5（wgpu 对位 `if (c.a < f32::from_bits(0x3c80_8081)) { discard; }`）；geoset/cliff 发射 fmt 实参域={0,2}（E-0300 增补四 O／增补八 E），非 0 恒 mode 2 ⇒ 阈值 4/255。
- **水体矩阵**：`headless.rs` 参照接线（ground/water/overlay 均逐帧 `write_view_proj(&cf.view_proj)`，WATER-PX 覆盖锚在案）；`windowed.rs` 仅 ground 接线，water 留在构造期顶视正交验证面。本地运行日志 `.local/window-move-fps/gmove-static-16000.stdout.log` 锚：`SCENE-WATER blocks=120 quads=1133 cells=2 tex=45of45`、旧 `SCENE-GEOSET ... declared=special0`；本刀修后 DotA 跑测输出 `declared=special2312`（slots 3943→3920、emissions 2919→2896，cliff 带 2233 条不变）。
- 零新 REA job；零 War3.exe 启动/附加；零运行期探针；零视觉判读；零 unicorn/执行台。

## 实现
- **水体 view_proj 接线**（`crates/war3/src/bin/game_client/windowed.rs`）：对局相机在场时，在地面 `write_view_proj` 之后补 `water.write_view_proj(&gfx.queue, &cf.view_proj)`（与 headless 线同形；overlay_gpu 按 R302 裁决仍不构建）。
- **地面 geoset 特殊格接线**（`crates/war3/src/bin/game_client/terrain.rs`）：`build_geoset_cpu` 由 w3e tiles 构造 `CornerRecordLoad` 记录，按 `FUN_6f72d060` 四路谓词 `special_cell(&records, data.width as usize, col, row, LAYER_CAP_DECLARED)` 逐格计算 `special_cells`（行主序，`(width−1)×(height−1)`）传给 `build_terrain_geoset`；崖/斜坡/特殊格不再入块级槽与格级 tile quad，由 cliff 带模型呈现（此前全 false ⇒ 拉伸地面 tile quad 叠画在悬崖格上）。
- **SCENE-GEOSET 日志与断言**（`world_build.rs`）：`declared=special{}` 输出真实 `geoset.special_cell_count`；`dota_menu_play_submits_twelve_taverns_to_the_scene` 增 DotA 特殊格锚 `2312`（cliff 发射 2233 维持）。
- **非不透明档 alpha test**（`crates/war3/src/render/terrain_geoset_gpu.rs`）：`SHADER_SRC` 增 `fs_alpha_test`（`bitcast<f32>(0x3c808081u)` 阈值 4/255 下 `discard`）；`geoset_fs_entry` 按档选择：Opaque→`fs`（mode 0 引擎关 alpha test），非 Opaque→`fs_alpha_test`（geoset/cliff 非 0 fmt 恒 2）。透明悬崖纹素不再写深度并遮挡后续片元/靠 α<4/255 混入。
- **验收测试**（`crates/war3/tests/render_terrain_geoset_e0300.rs`）：新增 `synthetic_alpha_plan_discards_below_four_255`（fmt=2 纹理 α=3/255 与 α=0 帧 RGB 一致＝被 discard；α=4/255 帧 RGB 变化＝过阈混合）；文件头声明补 alpha test 钉值。

## 验证
- `cargo check -p war3 --lib --bins`：EXIT=0。
- 定向套件：
  - `render_terrain_geoset_e0300` 6/7：新增 `synthetic_alpha_plan_discards_below_four_255` 绿＋`synthetic_alpha_plan_deterministic_without_oracle`／`synthetic_geoset_gpu_matches_cpu_oracle` 等绿；`frame3d_geoset_layer_composite_and_overlay_order` 失败为基线既有失败（`ingame-fps-fix-20261218.md` 已登记：还原 `terrain_geoset_gpu.rs` 基线同败，覆盖层纯色桶未绘）。
  - `render_terrain_water_e0300` 11/11 绿。
  - `render_terrain_geoset_source` 5/5 绿；`render_terrain_w13_e0300` 7/7 绿（含 `q2_special_cell_*` 与 `q5_blend_and_alpharef_*`）。
  - `render_terrain_cliff_shadow` 14/16、`render_terrain_geoset_band2` 6/8、`render_terrain_cliff_band` 6/8：失败项均为环境语料/临时目录（`(2)BootyBay.w3m 语料缺失`／临时地图写 `PermissionDenied`），非本刀面。
  - `cargo test -p war3 --bin game_client` 13/13 绿（含 `dota_menu_play_submits_twelve_taverns_to_the_scene` 新特殊格锚 2312 与 cliff 2233、`dota_world_display_sequence_gates_geoa_hidden_parts`）。
- `rustfmt --check`：本刀其余 4 文件 CLEAN；`windowed.rs` 唯一 diff 在既有 `mouse_pan.edge_delta` 行（他窗既存，不代改）；测试文件已 rustfmt。
- **全量未跑（多窗口令）**。窗口态水体/沟壑像素未复测（禁止视觉判读；以 headless 参照接线与日志锚为证）。

## 沿留
- 窗口态实跑复测（用户侧）与水体/沟壑最终画面确认；alpha test 仅覆盖 geoset/cliff fmt=2 阈值 4/255 支（mode 1 ALPHAKEY 192/255 不在 geoset 域）。
- 既有失败与沿留原样：`frame3d_geoset_layer_composite_and_overlay_order`（他窗既有）、overlay 真纹理档（R302）、worldrender 台账沿留。
