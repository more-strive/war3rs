# M19 纯消费写码窗任务记录：单人四子页共享列表与战役难度接线（E-0320）

- **日期**：2026-12-02
- **开工基点**：`406c2251`（E-0320 S4 取证提交后）
- **目标**：纯消费 E-0320 契约 C1–C3，把 `CustomCampaign(6)`、`ViewReplay(13)`、`LoadSaved(14)` 三文件列表屏接入统一 `CMapList` 渲染与鼠标/键盘交互链，并落 `Campaign(7)` `DifficultySelect` 难度状态机与 `CampaignListBox` 布局常量。零新 REA job、零 War3.exe 启动。
- **消费证据 ID**：`E-0320`（主契约 C1–C3）、`E-0316`/`E-0317`（共享列表与信息面板骨架）、`E-0123`/`E-0126`（四屏 case 表）。
- **资源 / REA 依赖**：复用既有 `testdata/WarcraftIIIFrozenThrone/`（语料无散 `.w3n/.w3g/.w3z`，测试以合成目录扫描闭包驱动真实 FDF 屏布局与交互）。

## 证据契约（写码前锁死）

- **C1（四模式目录根表与通用初始化）**：
  - `mode_root_dir(mode, profile, is_mp)` 复现 `FUN_6f2910d0`/`FUN_6f2a2070`：mode0=`Maps\`、mode1=`Save\Multiplayer\`/`Save\<Profile>\`/`Save\WorldEdit\`、mode2=`Replay\`、mode3=`Campaigns\`；
  - `SkirmishMapBrowser::init_mode` 复现 `FUN_6f29e5b0`（设 mode、`pref_id=0x4f` 禁写偏好、写 `current_dir`、清 `sub_path`/`dir_depth`/`total_added`、置 `ready=true`）；
  - `load_mode_root(scan, auto_select_idx1)`：枚举并仅在 `count > 1` 时自动选下标 1（`cmp [ecx+0x1f0], 1; jbe`）。
- **C2（CustomCampaign 6 / ViewReplay 13 / LoadSaved 14 统一运行态）**：
  - `SkirmishMapListState` 扩展 `container_frame`（屏 5=`MapListContainer`，屏 6/13/14=`FileListFrame`）与 `ok_case`（屏 5=`0xb`，屏 6/13/14=`0`）；
  - `MenuRuntime` 装配 `custom_campaign_list(6, Campaign)`、`view_replay_list(13, Replay)`、`load_saved_list(14, SignedReplay)`，经统一 `active_file_list(_mut)` 接入 `refresh()`（懒装载＋行渲染叠加＋`fontraster` 文本）、`pump_case_timers()`、`mouse::feed_button()`（点选/双击目录/双击文件派发 `ok_case`）、`window.rs` Backspace 目录上行。
- **C3（Campaign 屏 7 `DifficultySelect` 与 `CampaignListBox`）**：
  - `CampaignMenuState`：`NORMAL`/`HARD` 2 项菜单＋档案难度映射（`diff==2 → 1 HARD`，其余 `0 NORMAL`）＋`CampaignListBox` 精确位型布局常量（`0.28f×0.375f`、`(-0.01f, +0.0125f)`），挂入 `MenuRuntime.campaign_state`。

## 验收矩阵（先于改码锁死）

- **T1**：`mode_root_dir` 4 模式＋Save 三分支（Multiplayer/Profile/WorldEdit）＋`init_mode` 设 `pref_id=0x4f` 且清空旧子路径/深度；
- **T2**：`load_mode_root` 在 `count<=1` 不自动选、在 `count>1` 自动选下标 1，覆盖 `.w3z`/`.w3g`/`.w3n` 三模式过滤；
- **T3**：`CampaignMenuState` 2 项 `NORMAL`/`HARD`、档案难度 `0/1/2/3→0/0/1/0`、`CampaignListBox` 4 浮点位型精确对拍 E-0320 Q4；
- **T4**：真语料 `CustomCampaignMenu`/`ViewReplayScreen`/`LoadSavedGameScreen` 实测 `FileListFrame` 矩形发现＋点击选行＋双击进入/Backspace＋overlay 高亮与对应行图标（`icon-file.blp`/`icon-file-melee.blp`）quad 发射；
- **T5**：`menuflow::tests` 端到端走通单人菜单→CustomCampaign(6)/ViewReplay(13)/LoadSaved(14)/Campaign(7) 入场懒装载、点击选行、Backspace 与双击 OK 分发。

## 未决项（沿留 E-0320）

- ① `Campaigns.w3v` 任务进度持久化与 3D 战役背景切换；
- ② `.w3n`/`.w3z`/`.w3g` 元数据直读（当前走 `MapInfoPane` 回退）。

## 实现范围

- `crates/war3/src/glue/maplist.rs`（C1＋C3：`mode_root_dir`/`init_mode`/`load_mode_root`/`CampaignMenuState`）
- `crates/war3/src/menuflow/{maplist,assemble,runtime,mouse,window}.rs`＋`menuflow.rs`（C2/C3 统一接入与端到端测试）
- `crates/war3/tests/menu_sp_pages_e0320.rs`（新验收套件 T1–T4）

## 验证结果（2026-12-02 实跑全绿）

- `menu_sp_pages_e0320`：**4/4**（T1–T4 全过，含真语料 `CustomCampaignMenu`/`ViewReplayScreen`/`LoadSavedGameScreen` `FileListFrame` 布局、点选、双击进入/Backspace、高亮与图标 quad 发射）
- `menuflow::tests`：**31/31**（含 `single_player_four_subpages_filelists_and_campaign_difficulty`）
- 同域回归：`menu_maplist_ui_e0317` 5/5、`menu_maplist_e0316` 5/5、`menu_options_widgets_e0315` 6/6、`menu_nav_e0270_e0271` 9/9、`glue_cases_skirmish_e0229` 16/16、`game_client_menu` 11/11、`menu_all_screens_seq_e0306` 5/5、`menu_timer_wallclock_e0270` 5/5、`evidence_index_format` 5/5
- `cargo check --workspace --all-targets` EXIT=0；`cargo check -p war3 --features fontraster` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 31.26s）。

