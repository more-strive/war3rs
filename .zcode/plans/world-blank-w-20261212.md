# WORLD-BLANK-W 任务记录（2026-12-12，对局 HUD 定因消费窗，battle 台账 R255）

## 目标

用户报障：「现在虽然说进入了游戏主界面，什么内容都没有显示出来」——DOTA-START-W（R202）修复开始游戏交接后，世界相位（对局主界面）整屏无内容。本窗定因并修复 HUD 侧可证部分，其余分列沿留。

## 证据 ID / 资源 / REA 依赖（查库先行，零新 REA job）

- **E-0193** 事实B（CGameUI ctor 直建表；raw `e0193a-cgameui-frames` 伪码复读：`in_ECX[0x100]=FUN_6f0909c0(…)` 后紧跟 `(*(*in_ECX[0x100]+0xd0))()`）→ 补充定谳=CinematicPanel **建完即隐藏**；本窗新增消费注记（字节机械锚）。
- **E-0177** 极性定谳（vt+0xd4=槽53 显示／vt+0xd0=槽52 隐藏）。
- **E-0223** 2026-12-01 CornerSize 勘误（CinematicPanel 18=2×9 九宫）→ 本窗再勘正（ctor 隐藏 ⇒ 首帧 0）。
- **E-0183①** war3skins 裸名映射链（显式显示态 4 键解析验收沿用）。
- **E-0323** C1/C5（CCameraWar3 球坐标 eye/target 导出）、**E-0254** WRES-EV §1（FUN_6f0d31d0 透视／FUN_6f0d2ad0 look-at／FUN_6f368480→FUN_6f346980 每帧总装）、camstate——世界相机面查库引用（**未消费**，分列可写刀候选）。
- Game.dll sha256 `e04d1716…0c3a`／War3.exe `487622df…5e0f2` 动前实跑核验一致。
- 零桥探针 `evidence/parsers/probe_hud_cinepanel_ctorhide.py`（--write/--check 双跑 IDENTICAL）→ 摘要 `evidence/summaries/hud-cinepanel-ctorhide.txt`（14/14 PASS，sha256 `5bab3712…25c3c`）。

## 定因链（复现→归属→字节锚）

1. 复现：现发布包离屏驱动（`drive_dota.py`，窗口 y=-30000 离屏＋PrintWindow 800×600，非视觉判读=数值统计）LAN→创建→DotA→开始游戏：交接正常，世界相位帧非黑像素 **60350/480000** colors=1546；`--map` 直进/无头同数=非交接回归。
2. 像素归属（行带聚合）：非黑像素全部落在 y14..19×x0..639（顶黑边）与 y488..599（底黑边）两带=**CinematicPanel 两套过场黑边九宫**（首帧 18 quad 的唯一承担者；黑底盖满全屏）。
3. 定因①：原版 CGameUI ctor 建完该面板随即 vt+0xd0 隐藏（字节锚 0x6f34b3f0；建→隐线性 17 条零分支；ctor 体 vt+0xd0×1/vt+0xd4×0）——产品此前把它当首帧常驻发射＝报障 HUD 侧定因。

## 实现范围

- `hudframes/cgameui.rs`：`CtorFrameHide`/`CGAMEUI_CTOR_HIDE`（权威表）。
- `game_hud.rs`：`FIRST_FRAME_CTOR_HIDDEN`（∩FIRST_FRAME_EMISSION）、`apply_ctor_hidden_visibility`（bind 期置 flags_c 位0）、`cinematic_panel_visible` 读面、`apply_cinematic_visibility` 显式输入面（vt+0xd4/vt+0xd0；**显示触发源未取证=产品路径零调用点**，不自发展示）。
- `bind.rs`：bind 尾施加；`context.rs`：`FirstFrameStats::ctor_hidden`＋summary `ctor-hidden=` 字段；`first_frame.rs`：统计填充。
- 测试基线勘正（E-0223 后再勘正）：首帧 WaitWorld=0 quad/0 纹理；显式显示态=18 quads/4 裸名皮肤解析；Ending=9（0+GameResultBackdrop）。新件 `hud_cinepanel_ctorhide_e0193_e0177.rs`（字节锚+摘要身份钉+行为面）；模块单测 `ctor_hidden_set_matches_ctor_hide_table`（权威表∩发射集互证+CGAMEUI_CTOR_FRAMES join）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- lib `game_hud::` 模块单测 **20/20**；`game_hud_e0209` **8/8**、`game_hud_render_e0209` **2/2**、`game_hud_world_e0209` **3/3**、`game_hud_session_e0255` **6/6**、`battle_hud_e0333f` **12/12**、`hud_cinepanel_ctorhide_e0193_e0177` **3/3**（全部测试 exe 拷用户 Temp 通道执行，cwd=项目根）。
- `cargo check -p war3 --lib` EXIT=0；触及十二件 `rustfmt --edition 2021 --check` 幂等；行尾守卫：game_hud.rs/context.rs/session_e0255/tr-battle.md 纯 CRLF 保持（rustfmt 归 LF 后字节级回写），e0193.md/台账/新件纯 LF。
- debug 构建实跑对照（`cargo build -p war3 --bin game_client --features "render win32"` 单次增量 1m40s——**非 release/出包**）：修复后世界首帧 nonblack **465175**/480000 colors=40098（修复前 60350/1546；after-00..08 五秒窗全满屏世界帧）；after-09 黑屏=预算 60s 尾段会话已走既有 BackToGlue 退出链（日志 exited=true，GATE-CLOSED 既有相位行为，非本刀回归）；SUMMARY hud_quads 18→0 如实反映新基线；PLAYABILITY playable=false 红线维持。

## 未决项 / 沿留移交

1. **对局相机承载未接线（可写刀候选）**：E-0323 C1/C5 球坐标 eye/target（`world_runtime::camera_fog::CameraState::eye_position` 已实现）×E-0254 WRES-EV 透视/look-at×camstate 域值全在库；现状=地形顶视正交验证面矩阵（GeosetRasterView 16px/格）＋模型层 CAMS[0]/fallback（SCENE-ENTITIES camera=fallback）。接线刀面=camstate 域值→eye/at/fov→显式矩阵接口（frame3d TerrainCameraFrame/WorldModelsGpu view_proj），预期值取库内公式逐位对拍。
2. 控制台皮肤（war3skins ConsoleTexture*）未实现=ConsoleUI/ResourceBarFrame/UpperButtonBarFrame 0 quad（既有沿留）。
3. 惰建 34 帧（FUN_6f1c2a90 编排）与世界启动门（E-0231 F3 站，GATE-CLOSED 显式注入纪律）既有沿留。
4. CinematicPanel 显示触发源（过场模式族 vt+0xd4 施加方）待取证。
5. 本机 War3.exe 运行禁令/口径照 AGENTS.md 现行（本窗仅自产程序离屏驱动，零 War3.exe 启动/attach、零运行期探针、零视觉判读）。

## 班中事故（自检即修，记忆配方再证）

- e0209 两处路径字面量单反斜杠：Git Bash **引号 heredoc 也半化反斜杠**（[[win-gitbash-heredoc-backslash-halving]] 再证）→ Write 落脚本文件修复。
- e0209.md 追加把每行写成 `\r\r\n`（append 对已 CRLF 原文再 replace `\n→\r\n`）→ 按 HEAD blob 真身＋纯 LF 增量重建（numstat 23/0 纯追加，盘面纯 CRLF）。
