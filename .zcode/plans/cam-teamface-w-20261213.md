# CAM-TEAMFACE-W 任务记录（2026-12-13，世界场景模型队色施加窗，battle 台账 **R293**〔开工实读前沿 R292＝WSIM-W21 本班顺延；预取 R292 被其先落库占号＝让号实取 R293〕）

## 目标

落 R286 设计沿留：世界场景模型队色施加（replaceable 1/2 部件按 corpus 队色谱烘焙——per-template 承载；per-instance owner 施加=沿留）。

## 证据 ID / 依赖

- R286 设计（worldrender-teamcolor-w-20261212 沿留）＋e0279 消费注记四（SPLAT-EV 队色面：键 1=TeamColor/键 2=TeamGlow 字节背书）＋`team_colors::corpus_paths()`（TeamColor/TeamGlow 00..15 16 色谱）。
- E-0235 刀3 灰阶回退面（build_with_team 消费先例）＋render_team_color_e0279 套件（22/22 回归）。
- R289 tree_replaceable 面（replaceable 键补全先例——组合面双输入共存承载）。

## 落码（三件）

1. `game_frame.rs`：`from_reader_with_team(read, path, team)`＋`from_reader_full(read, path, team: Option<&TeamColorMeshInput>, repl: &[(u32,String)])` 组合形——from_reader_impl 穿线 team 参数（Some=ModelMesh::build_with_team 队色槽烘焙/None=build 既有承载）；from_reader 委托 None/空=行为零变化。
2. `world_scene.rs`：`WorldScene` 增 `team_input: Option<TeamColorMeshInput>` 字段＋`set_team_input(index)`（corpus_paths 16 色谱下标取对；须在模型装载前设定）＋`ensure_model` 四分支穿线（team×tree_tex 双输入组合——from_reader_full/with_team/with_replaceables/from_reader 四面分派）。
3. `world_build.rs`：scene 构建后 `set_team_input(12)` 接线（12=中性被动〔声明入参；引擎 per-owner 运行期施加=沿留〕）。

## 验证（定向；全量未跑〔多窗口令〕）

- 驱动零回归：SCENE-ENTITIES 109/109 loadfail=0（TeamColor12.blp 1,368 B/Glow 实读在谱＝队色纹理装载链通；tex_failed 软记录面零新失败）。
- lib **1128/1128**＋render_team_color_e0279 **22/22**＋rustfmt 三件幂等＋check EXIT=0。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 沿留移交（R294 起）

1. per-instance owner 队色施加（运行期槽面——多玩家地图单位/建筑 owner 色区分；entity_render bind_with_team 逐实例面接线）。
2. Blight 变体＋tileset 映射表（R289 沿留）＋引擎类实参（未决②，OVLFIX R294 沿留）。
3. R279 清单余项。
