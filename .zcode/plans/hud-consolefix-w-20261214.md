# HUD-CONSOLEFIX-W 任务记录（2026-12-14，对局控制台贴图＋世界模型材质两刀消费修复窗，battle 台账 **R329**）

## 目标

用户反馈打开 DotA 进入游戏主界面显示不对并附截图定位（仅作报障部位定址，零视觉模型/观感推断，全部修改由 MPQ 原版 FDF 与在库 Game.dll 逆向证据机械推导）。本窗消费既有闭合证据，连续落两把纯消费修复刀：

1. **刀一（对局 HUD 控制台贴图四修）**：
   - 修 `texture_face_texcoord` 的 FDF `TexCoord` 四分量轴序（`[u0,u1,v0,v1]` → `DrawQuad::uv` 的 `[u0,v0,u1,v1]`），并按 `FUN_6f096610` 补 `u1>1 || v1>1` 平铺标志门；
   - 修 `merge_draw_list` 与 `skins_resolved` 重映射漏传 `texture_modes`（此前合并后 `ALPHAKEY=1` 退化为 `0=DISABLE`）；
   - 修 `HudRuntime::first_frame()` 定标由 `scale = width`（`800.0@800×600`）切到 `UiScale::from_host(&host)`（`x=W/0.8, y=H/0.6 = 1000.0@800×600`），消除底/顶带中间 20% 断口；
   - 消费 `ResourceBarFrame` 右上角锚点（`CGameUI` ctor `0x6f34_ac85` 锚 2↔2），将三资源图标归位右顶带。
2. **刀二（对局 3D 世界模型材质管线三修）**：
   - 废除 `PartPipeline::for_part` 对局支 `filter_mode & !1` 剥位欠账，改走 `MenuMaterial::from_layer` 单一源（`M={0→0,1→1,2→2,3→3,4→3,5→4,>5→0}`）；
   - 对局路径深度比较/写两位并入设备态机引擎式（`world_effective_state`：基态 ∧ ¬旗；CULL 沿留关不越界）；
   - 实例路经 `PartMat.ext.x` 承载逐部件 E-0234 `alpha_ref`（替换段内硬编码 `0.0` 哨兵为 `-1.0`＋`max(u.alpha_ref, part.ext.x)`），并把 `frame3d/encode.rs` 世界模型 pass 改为跨渲染器两相序（`DrawPhase::Pass` 逐趟带先于 `DrawPhase::Distance` 距离带）。

## 号位史与开工对账

- 基准哈希动前 certutil 实跑一致：`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 哨兵 `python -I scripts/window_stage.py sentinel --fix` CLEAN；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 release 出包（遵 2026-12-12 不自启出包令）。
- 号位让号史：开工 HEAD `88c52e93`（台账 R325，盘面 WSIM-EV33 预占 R326）→ 初取 R327 → 班中 WSIM-EV33（`c4fdfe67` R326）、WSIM-W30（`5b91fd8d` R327）、WSIM-EV34（`aa9de6e7` R328）先后落库，且盘面 `ovl-face-fix-w-20261214.md` 预占 R328 → 顺延让号实取 **R329**（代码与测试内全部标记同步改 `R329`，零残余 `R327`）。
- 班中并行窗前移复核：`ace4a3f2`（第四轮模块拆分）把 `frame3d.rs` 拆至 `frame3d/encode.rs`，与本窗 `encode.rs` 改动区域（世界模型 pass 循环）逐字兼容、零覆盖；`2e4acb4c`（`LOADING-SCREEN-W`）、`e28cd148`（`MENU-W29`）、`4070b1f4`（`INDEX-W25`）、`86108b3d`（`MENU-EV41`）、`f3df0da1`（`RENDER-EV-97`）均零涉本窗 `crates/` 文件面；盘面他窗未提交件（`terrain_overlay/*`、`menuflow/maplist/minimap.rs`、`bin/game_client/headless.rs`、`docs/evidence/e0165.md`、`docs/evidence/e0340.md` 等）零触碰零卷入。

## 证据 ID 与资源/REA 依赖（查库先行，纯消费零新 job）

- **E-0085**（`evidence/summaries/e0085-value-semantics.txt:80`）：Texture 块 `c990` case `0x1da`（`TexCoord`）4 float 依次落 `node+0x48 / +0x50 / +0x44 / +0x4c`；AlphaMode 枚举 0..5。
- **E-0223** 事实②④⑤⑦（`docs/evidence/e0223.md`，raw `out-20261113044727-e0223a-simpletexture-y7ca.json`、`out-20261113050157-e0223b-texture-draw-ux7h.json`、`out-20261112015556-e0169c-callers-zb6n.json`）：`FUN_6f096610` 检 `1.0 < *(node+0x50) || 1.0 < *(node+0x4c)` 设平铺旗→`FUN_6f0c11e0`→`FUN_6f0c0ef0(node+0x44)` 写四角 UV 匹配 `FUN_6f0c0e60` 顶点序 `(TL,BL,TR,BR)` ⇒ `DrawQuad::uv = [raw[0], raw[2], raw[1], raw[3]]`。
- **E-0209** 增补⑦（`docs/evidence/e0209.md:479`）与生效语料直读（`War3Patch.mpq`：`ConsoleUI.fdf` sha16 `76a3208eef2cbfa8`、`ResourceBar.fdf` sha16 `88a62703a9a8a023`、`UpperButtonBar.fdf` sha16 `f185b4f4dc4d7eca`）：`TexCoord` 纵横比与 0.8 满宽布局双互证。
- **E-0235** 定标勘误（`crates/war3/src/fdf/layout.rs:89-99` `UiScale::from_host`）：UI 空间 `[0,0.8]×[0,0.6]` 分轴定标 `(W/0.8, H/0.6)`（800×600 下 `1000.0`）。
- **E-0333** C-EV10-5（`docs/evidence/e0333.md:866,875,914`、`crates/war3/src/game_hud/frame_chain.rs:38-42,500`）：`CGameUI` ctor `0x6f34_ac85` 锚 `ResourceBarFrame` 锚 2（上右）↔`CGameUI+0xb4` 锚 2（上右）偏移 `(0,0)`。
- **E-0303** 第 52 轮落码契约 4（`docs/evidence/e0303.md:224`，`evidence/summaries/e0303-model-matfmt.txt` `dd3999cd…`）、勘误·事实㊻–㊽（`e0303.md:703-775`，`e0303-devstate-polarity.txt` 90/90）、事实⑲＋**E-0291** 事实①（提交分拣门 `fmt<2` 逐趟带先于距离带）、**E-0234** m/n 六档混合与 alpha ref 表 `{255,192,4,4,4,4}`。

## 实现范围

1. **刀一（控制台 HUD 贴图与布局）**：
   - `crates/war3/src/render/frameui.rs`：新增 `TEXCOORD_FDF_ORDER = [0, 2, 1, 3]`，`texture_face_texcoord` 按 E-0085/E-0223 重排 `[f0, f2, f1, f3]`。
   - `crates/war3/src/render/frameui/walk.rs`：`emit_texture_face` 接入 `tile = uv[2] > 1.0 || uv[3] > 1.0` 传 `ui_texture_flags(tile)`（匹配 `FUN_6f096610`）。
   - `crates/war3/src/game_hud.rs`：`merge_draw_list` 补齐 `texture_modes` 随表合并；切换 `walk_screen_with_widgets_xy` 与 `UiScale` 导入。
   - `crates/war3/src/game_hud/result_dialog.rs`：新增 `ending_emission_rect_xy`（`ending_emission_rect` 委托零破坏）与 `first_frame_anchored_rect`（`ResourceBarFrame` 消费 `frame_chain::anchor_point` 右上角锚 2↔2）。
   - `crates/war3/src/game_hud/first_frame.rs`：`UiScale::from_host(&host)` 分轴定标；`ResourceBarFrame` 按锚定矩形走查并 `translate_to_host`；`skins_resolved` 重映射同步重建 `texture_flags` 与 `texture_modes`。
   - `crates/war3/tests/hud_console_tex_e0209.rs`：更新 9 面 UV 钉值并新增 `first_frame_console_uv_alphakey_scale_and_resourcebar_topright_r329`（覆盖 ALPHAKEY 保留、800×600 底/顶带无缝铺满、三图标右上锚定、1280×720 宽屏分轴）。
   - `crates/war3/tests/game_hud_e0209.rs`：按 `UiScale::from_host`（`800→1000`）重钉 `GameResultDialog` 三处 `first_frame` 像素锚（11/11 仿射对拍机械复算 `AFFINE-CHECK ALL-OK`；直调 `ending_emission_rect(..., 800.0)` 保持不变）。
2. **刀二（对局 3D 世界模型材质管线）**：
   - `crates/war3/src/render/model3d/pipeline.rs`：新增 `world_effective_state(flags)`（深度比较/写同 `menu_effective_state`，CULL 沿留关）；`PartPipeline::for_part` 对局支废除 `filter_mode & !1` 改用 `part.menu_material.blend_mode`＋`world_effective_state`；`PartMat` 扩 `ext: vec4f` 载逐部件 `alpha_ref`（48B），片元取 `max(u.alpha_ref, part.ext.x)`。
   - `crates/war3/src/render/model3d/draw.rs`：实例段 `alpha_ref` 改哨兵 `-1.0`；新增 `DrawPhase::{Pass, Distance}` 与 `draw_instances_phase`（`draw_instances` 保留向后兼容）。
   - `crates/war3/src/render/model3d/instance_pose.rs`：新增 `draw_pose_instance_phase` 复用 `emit_instances`。
   - `crates/war3/src/render/model3d.rs`：重导出 `DrawPhase` 与 `world_effective_state`。
   - `crates/war3/src/render/frame3d/encode.rs`：`war3-frame3d-worldmodels-pass` 改为先全渲染器 `DrawPhase::Pass`（档 0/1 写深度）再全渲染器 `DrawPhase::Distance`（档 ≥2 不写深度）。
   - `crates/war3/tests/world_material_r329.rs`（新，4 测 WARP 真渲染）：T1 档位跳转表网格＋渲染双层钉、T2 深度态 13 组合极性＋CULL 沿留关、T3 实例路逐部件 alpha test（128/192 丢弃、193 混合保留、filter 0 禁测）、T4 加色件正反序均 `[128,0,128]` 两相序判别。
   - `crates/war3/tests/menu_band_order_e0274.rs`：`warp_guard_non_menu_pipeline_unchanged` 由旧作用域守卫改写为引擎深度态契约断言。

## 验证结果（聚焦定向；全量未跑〔多窗口令 2026-12-05〕）

- **编译检查**：`cargo check -j 2 -p war3 --lib` **EXIT=0**（0 warning）；`cargo check -p war3 --bin game_client --features "render win32"` **EXIT=0**（0 warning）。（注：`cargo check --all-targets` 遇 1 处 HEAD 既有红 `crates/war3/tests/stopmap/select.rs:302` 非穷尽 `TriggerJournalOp::FamilyDispatch/Family4Patrol*` match，属 `tick_exec` 域，非本窗文件，不代修。）
- **定向集成套件（32 套件 261/0 全绿，WARP 软件适配器真跑零 SKIP，用户 Temp 通道，基 HEAD `4070b1f4`）**：
  - 刀一（11 套件 61/0）：`hud_console_tex_e0209` **5/5**、`game_hud_e0209` **8/8**、`game_hud_render_e0209` **2/2**、`game_hud_session_e0255` **6/6**、`game_hud_world_e0209` **3/3**、`hud_cinepanel_ctorhide_e0193_e0177` **3/3**、`battle_hud_e0333f` **12/12**、`hud_backdrop_e0255` **5/5**、`frameui_e0216` **6/6**、`frameui_texture_e0223` **9/9**、`frameui_slotquad_e0222` **2/2**。
  - 刀二（21 套件 200/0）：`world_material_r329` **4/4**、`menu_band_order_e0274` **11/11**、`world_scene_e0249` **5/5**、`world_scene_threemaps_e0282` **2/2**、`world_scene_owner_team_e0264` **2/2**、`world_scene_e0281` **4/4**、`render_frame3d` **13/13**、`render_game_frame` **4/4**、`model_palette_e0260` **5/5**、`battle_unit_anim_integrate_e0332` **12/12**、`render_team_color_e0279` **25/25**、`battle_upres_e0264` **24/24**、`menu_cull_e0303` **5/5**、`menu_shading_e0304` **10/10**、`menu_layer_alpha_e0303` **4/4**、`menu_texanim_e0303` **6/6**、`anima_billboard_e0302` **8/8**、`anima_seqclock_e0302` **14/14**、`entity_render_e0235` **9/9**、`entity_model_binding_e0229_e0235` **9/9**、`game_camera_render_e0323` **3/3**。
- **lib 自家模块单测**：`game_hud::` **20/20**、`render::frameui` **5/5**（`render::model3d` 0、`render::frame3d` 0）。
- **三变异判别验证（`world_material_r329`）**：
  - 变异 A（还原旧对局支 `filter_mode & !1`＋`Less/write`）：T1–T4 **4/4 全红**，`menu_band_order_e0274` 守卫红；
  - 变异 B（实例段 `alpha_ref=0.0`＋禁用 `part.ext.x`）：仅 T3 红（3P/1F），`menu_shading_e0304` 10/10；
  - 变异 C（世界 pass 退回单趟登记序）：仅 T4 红（3P/1F），`render_frame3d` 13/13。
- **格式与行尾**：触及 14 件 `rustfmt --edition 2021` 14/14 幂等；行尾逐件保形（LF 件纯 LF；`game_hud.rs`/`model3d.rs`/`menu_band_order_e0274.rs` 纯 CRLF；`instance_pose.rs` 盘面 CRLF/入库 LF）。
- **未跑项（如实）**：全量门未跑（多窗口令）；隔离树冷编译未启动（实测本机 commit 余量 6.3–8.2 GB < 10 GB 内存护栏，改走 `-j 2` 主目录增量构建验证）；`dist/game-client` release 出包未执行（用户 2026-12-12 令：不自启出包，待用户确认后另行打包）。

## 未决项 / 沿留移交（R330 起）

1. **对局 CULL（背面剔除）**：`world_effective_state` 维持 `cull_back: false`——对局视图基与实例世界矩阵下的屏面绕序符号验收向量未立，独立刀解锁。
2. **对局世界模型层 alpha 帧字节（E-0303 契约 7/8）与实例路 GEOA 可见度门**：`Model3dRenderer::with_skeleton` 维持 `menu_materials=false` 的 `alpha=1.0`，且 `emit_instances` 未接入 `geoset_alpha.visible` 门。
3. **跨对象距离带带内序（E-0274 事实④ q2 键→视距²）**：两相序仅保「写深度件先于不写深度件」，半透/加色物体间按视距排序沿留。
4. **对局 HUD 余项**：`UpperButtonBarFrame` 四按钮（`SIMPLEBUTTON` 状态面）、资源栏数字/维护/Tooltip `String` 字形 pass、小地图/头像/血条/惰建 34 帧、玩家种族→皮肤节接线。
5. **EVIDENCE.md / TRACKS.md 索引 token**：归收班/索引补登窗（本窗零触碰）。
6. **HEAD 既有测试编译红登记**：`crates/war3/tests/stopmap/select.rs:302` 缺 `TriggerJournalOp` 三新变体（归 `tick_exec` 域窗）。
