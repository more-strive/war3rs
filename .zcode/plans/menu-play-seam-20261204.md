# 单人 Play 生产断点刀（2026-12-04）

窗口：菜单线写码窗——接通 Main Menu → Single Player → Skirmish → 选图 → Play →
LoadSession → WorldEntryChain 第一处生产断点，并交付从正常入口触发的回归。
基点 ae048c23（开工核对 HEAD 一致；War3.exe `487622df…5e0f2`、Game.dll
`e04d1716…0c3a` 与 EVIDENCE 基准一致；sentinel clean）。

## 目标

- 菜单相位内 Skirmish Play＝启动体面（E-0229 面2⑤⑧）：地图门→请求登记→
  `SetScreen(1)`→装载任务种子→菜单相位终止→移交世界相位。
- 世界相位以 `LoadSession::from_play_request`（origin=MenuPlay；572de224 刀F3
  既有 API）消费请求，落 `WorldEntryChain`（既有 --map 路径同形）。
- 一次 Play 恰一次装载请求。

## 证据 ID（查库命中即引用，零新 REA job、零新 E-ID）

| 段 | 证据 | 消费位 |
|---|---|---|
| Play 处理器门（可见门 FUN_6f0be360(1)＋地图门 FUN_6f292200=选中非空∧type∉{5,6}；失败尾=取串 FUN_6f090b00(0x200)+错误框 FUN_6f29e8f0(0,0,0,4,1)） | E-0229 面2⑤＋E-0317②（谓词已建模 `has_valid_map_selection`） | menuflow/runtime.rs `LoadEntryRequested` 消费块门 |
| 地图路径 FUN_6f29be90（entry+0x4c 全路径＋偏好回写） | E-0316③／E-0317② | `selected_map_path()`（既有 M17 接线） |
| 旗标打包器 FUN_6f2c1510（param_4 域，落请求对象 +0x10） | E-0321①（pack_flags 精确复现已落 M20） | 随行 `PlayHandoff.adv_flags`（世界相位消费沿留） |
| 请求填充 FUN_6f2d8970 载荷具名形（+0x14=路径 0x104、+0xc=param_3 门位 0x200）＋通道段折并 | E-0229 面2⑤＋572de224 刀F3（`game_session::PlayRequest`/`from_play_request`，接收端派发环 E-0229 未决4 未证不建通道模型） | `play_handoff.request`＝`PlayRequest{map_path, flags=PLAY_REQUEST_GATE_BIT}` |
| 启动体 FUN_6f2848d0＝路径门+SetScreen(1 Loading)+FUN_6f1c5bb0 世界启动 | E-0229 面2⑧／e0212j | SetScreen(1)+队列种子（既有）；菜单相位终止=FUN_6f1c5bb0 面产品承载 |
| 装载序 classify→存在门→容器链→w3i→双校验→w3e→j→会话 | E-0212／E-0228（LoadSession run 全链既有） | 世界相位 `from_play_request(...).run()` |
| 会话→世界入口链 | E-0231 刀5（WorldEntryChain） | 既有组合（--map 路径同形） |
| 装载屏预算泵三分支＋+0x1f0 预算 | E-0271③④（loadingpump 既有消费） | 装载泵不触碰；逐帧耦合沿留（见未决） |

## 实现范围

1. `menuflow.rs`：`PlayHandoff{request, adv_flags}`＋`MenuExit{Code, Play}`＋
   `run_with_play_handoff`（`run` 包装保 menu_preview 旧语义）；headless 驱动
   **帧节拍 25ms 显式墙钟推进**（E-0270⑤ 定时器泵脚本帧界推进；frame_driver
   `fixed_cadence` 同源锚——此前 headless 不推钟，SP→Skirmish 等 0x1a 回投链
   脚本驱动不可达；既有 bin 短脚本帧 ≤13=0.325s 零波及）。
2. `menuflow/runtime.rs`：`MenuRuntime.play_handoff` 字段；Play 消费块加地图门
   （拒=错误框面结构化行 `PLAY-GATE-REJECTED`，不切屏不登记）＋请求登记
   （`PLAY-REQUEST-REGISTERED` 结构化行）；refresh 屏 5 懒装载后加
   `MAPLIST-GEOMETRY` 审计行（列表行命中坐标单一源=容器矩形+行高；行帧为动
   态渲染叠加非槽55 注册控件，MOUSE-CANDIDATES 不覆盖）。
3. `menuflow/window.rs`：交接=退出条件之一；`run_windowed` 返回 `MenuExit`。
4. `bin/game_client/main.rs`：相位分派改交接形；`MENU-PLAY-HANDOFF` 结构化行；
   请求路径按安装根解析（组合根承载：引擎侧 Ordinal_289/Storm 按安装根解析
   请求 +0x14 路径〔E-0048 路径域〕；产品=相对路径按 --datadir 接绝对）；装载
   分派=交接时 `from_play_request`、否则既有 `LoadSession::new`；
   `SESSION-STARTED` 加 `origin=menu-play|loadfile`。

## 验证结果（隔离树 `.local/menu-play-seam-20261204/iso`；git archive ae048c23
＋本窗六文件 overlay；testdata Junction＋独立 target）

- 共享树 lib 被他窗（battle-item2-w）在途态顶红（item_natives.rs 缺字段，非本
  窗文件）——按 COLLABORATION 纪律不改他窗文件，验证走隔离树。
- `cargo check -p war3 --all-targets`：**0 error**（基线族警告外无新告警；
  fmt 后复验同绿）。
- `cargo test -p war3 --lib menuflow::tests::`：**34/34**（32 既有＋新增
  `skirmish_play_map_gate_rejects_without_selection`＋
  `menu_play_handoff_reaches_load_session_and_world_entry_chain`；既有
  `skirmish_play_enters_loading_screen` 改注入选中＋请求登记断言）。
- `cargo test -p war3 --test game_client_entry`：**8/8**（7 既有＋新增
  `menu_play_normal_entry_gate_rejection_no_selection`——真实子进程
  MM→SP→Skirmish→Play 无选中→`PLAY-GATE-REJECTED`＋停留屏 5＋零交接零
  世界相位；正例 e2e 见「⑧a 沿留」）。
- 同域回归批（fmt 后复跑）：`glue_cases_skirmish_e0229` 16/16、
  `game_client_menu_mouse` 9/9；批内 12 套件全绿（含 `game_client_menu`
  11/11、`menu_maplist_e0316` 5/5、`menu_maplist_ui_e0317` 5/5、
  `menu_skirmish_deep_e0321` 4/4、`menu_sp_pages_e0320` 4/4、
  `menu_nav_e0270_e0271` 9/9、`game_session_pause_play_e0213_e0229` 10/10、
  `world_entry_e0231` 11/11、`evidence_index_format` 5/5、
  `game_client_script` 8/8 等——读数块逐套件 `0 failed`）。
- rustfmt 触及文件 clean；rustfmt 子模块递归波及的 18 个非本窗文件已按
  HEAD 回退（mouse/maplist/campaign/cornerseq/lan{,4 子}/options_widgets/
  bin 子模块——纯导入排序 churn 非本刀面）。
- **行尾勘误（wstage-eol-guard 同坑）**：rustfmt 把 runtime.rs 工作副本翻成
  LF（HEAD 存储=crlf）造成整文件级假 diff；已按 HEAD 形恢复 CRLF，diff 回
  内容级（+112/−38）。
- **workspace test 门**（隔离树 `cargo test --workspace`）：38 套件 ok＋
  **唯一红=menu_panel_alpha_fix_e0307::
  warp_top_right_panel_parts_render_nonzero_at_stand**——E-0307 M10 WARP
  既有白名单红（R89 2026-12-04 同款「全量门 363 块 3869/1〔唯一红=菜单
  WARP 归菜单线〕」在案；本刀零触碰 render/anima 域）。
- **build 门**（隔离树 `cargo build --workspace --release`）：**Finished
  release in 2m 11s，退出码 0**。
- 共享树 lib 终态未复跑（他窗 battle-item2-w 在途）；提交基点=开工 ae048c23
  核定，EVIDENCE/TRACKS 外科 blob=HEAD+本窗行。

### ⑧a 沿留：bin 级正例 e2e headless 不可达（如实登记）

`skirmish_V1` 偏好缺省=空串（E-0009 表）→屏 5 懒装载按 E-0316② 空串早退
（MAPLIST-SKIP，列表空无行可点）；`--prefs-store registry` 在缺省 feature
（win32 关）下=结构化跳过；无 CLI/文件种子通道。正例全链回归=lib 接缝测
（真实输入链→Play→from_play_request→WorldEntryChain WorldInitialized）；
真偏好数据/在窗 e2e 归 TR-HARNESS/他机。测试文件内留 ⑧a 注记块。

## 证据契约要点（验收输入/预期）

- 正例：MM→SP→Skirmish→真档选中（Booty Bay 提取承载）→Play→屏 1＋队列种子
  1＋请求 {map=选中路径, flags=0x200, adv_flags=0x678〔打包器产物=0x600+0x40
  +0x30+0x8；0x648=引擎默认旗标寄存器值非打包器产物〕}→from_play_request→
  Started→WorldEntryChain::begin_world 过终门→`ChainPhase::WorldInitialized`。
- 拒绝分支（E-0229 面2⑤ 失败尾）：无选中 Play→停留屏 5、无装载运行态、无请
  求登记（bin 级=语料 Maps 树空重打包天然无选中）。
- headless 帧节拍：SP 点击帧 0、Skirmish 点击帧 20（0.5s，早于入场布防 0x1a
  到期帧 28〔armed 0.025s+delay 0.666s〕——模式字段写由该唯一 0x1a 回投切屏，
  E-0270③）；双击窗 400ms。

## 未决项（登记，交后续窗）

1. 装载屏逐帧预算泵（E-0271④ `FUN_6f30e910` 会话装载查询）与真实装载会话的
   逐帧耦合——本刀交接在启动体面（SetScreen(1)+种子→世界启动），装载屏视觉
   连续性与逐帧进度=呈现域（TR-GLUE/TR-HARNESS）。
2. adv_flags（param_4）世界相位消费（槽位/速度/观战旗进对局配置）——未证消费
   点不冒充，随行承载。
3. 在窗（windowed）菜单→世界双 winit 循环链（winit 0.30.13 顺序双循环）——
   本机不验证，归他机/TR-HARNESS；headless 链已回归。
4. 引擎侧偏好转相对路径的 Storm 解析域（E-0048）——产品组合根解析=工程承载，
   LoadSession 存在门 CWD 语义不动（game_session 归对局线域）。
