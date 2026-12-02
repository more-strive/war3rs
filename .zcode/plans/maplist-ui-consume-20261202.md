# M18 纯消费写码窗任务记录：Skirmish MapListBox 行渲染·点击导航·MapInfoPane 联动

- **日期**：2026-12-02
- **开工基点**：`0524277b`（E-0317 S3 取证提交后）
- **目标**：纯消费 E-0317 契约 C1–C4（＋既登记 E-0316/E-0277/E-0169/E-0212），落地 Skirmish 屏（屏 5）地图列表行渲染、鼠标点选/双击导航/Backspace 上行、`CMapInfoPane` 200ms 防抖与地图元数据联动，以及 Skirmish 偏好基址 `0x42` 勘正。零新 REA job、零 War3.exe 启动。
- **消费证据 ID**：`E-0317`（主契约 C1–C4）、`E-0316`（浏览器主体）、`E-0169⑦`（行距 `0.02f`）、`E-0277④`（首可见行与行命中）、`E-0212`（`.w3i` 分段解析 `parse_w3i_info`）。
- **资源 / REA 依赖**：复用 `crates/war3/src/mapload/w3i.rs` 与既有 `testdata/WarcraftIIIFrozenThrone/`（语料 Maps 树空重打包，测试以合成目录树＋合成/真实 `.w3i` 字节驱动）。

## 证据契约（写码前锁死）

- **C1（偏好基址勘正与自动装载回落）**：
  - `PREF_ID_BASE = 0x42`（Skirmish：`0x42+clamp(v,0,1)`，RoC=`0x42`/TFT=`0x43`）；同步提供 `PREF_ID_BASE_LMCREATE = 0x44`、`PREF_ID_BASE_BNCREATE = 0x46`；
  - `autoload_or_fallback` 复现 `FUN_6f29b820`：先试读偏好装目录，未命中则选首条 `type ∉ {5, 6}` 非目录项并标记滚动对位。
- **C2（`CMapListBoxItem` 行渲染规则）**：
  - 行距 `0.02f`（UI 域）、文本可用宽 `row_w - icon_w - 0.015f`（`0x3c75c28f`）；
  - 7 项行图标表（`0x6f9757fc`）、玩家数角标仅 `type ∈ {0, 1}` 显示；
  - 选中底框 `0x990000ff`、四色字色（普通 `0xffffffff`、聚焦选中 `0xffffcc00`、上级 `0xffaaaaaa`、版本不符 `0xff666666`）；
  - 通过 `WidgetRenderOverlay.map_list_rows` 在 `MapListContainer` 矩形内发射高亮底框与行图标 quad，并在 `fontraster` 下发射行标题与角标文本。
- **C3（点击选图／双击导航／Backspace 上行）**：
  - `MapListContainer` 内单击命中行号 → 更新选中并走 case8 联动（有效地图写回偏好并触发 `MapInfoPane::set_map_path`，目录/无效清空 `MapInfoPane` 并隐藏 `TeamSetup`）；
  - 双击按 `0x6f296760` 跳表分流：`0..4` → Play、`5` → 下行进入子目录、`6` → `dir_up`；
  - Backspace → `dir_up`（深度 0 早退、深度 1 清 `sub_path`、深度 >1 去末段）。
- **C4（`CMapInfoPane` 200ms 防抖与字段解析／回退）**：
  - `set_map_path(path, now_ms)` 写 `pending_path`、200ms 内刷新 `last_set_ms`、置 `dirty=true`；
  - `tick(now_ms)` 在 `dirty && now_ms > last_set_ms + 200` 触发装载；
  - `clear()` 清空路径与 5 项显示文本、隐藏两图标；
  - `.w3i` 成功解析填地图名/人类玩家数/建议人数/尺寸分档/地貌/描述＋`MaxPlayersIcon`×3/`AuthIcon`×4；无档或失败回退裸文件名＋5 项 `UNKNOWNMAP_*` 键。

## 验收矩阵（先于改码锁死）

- **T1**：C1 三屏偏好基址（`0x42`/`0x44`/`0x46`）与 `FUN_6f29b820` 自动装载命中/未命中回落首非目录项；
- **T2**：C2 7 项行图标表、角标显隐、四色规则、聚焦选中金字 `0xffffcc00`、可用宽 `0.30 - 0.02 - 0.015 = 0.265`（逐位对拍 E-0317 Q4）；
- **T3**：C3 `FUN_6f292200` 五态谓词、双击跳表 0..6、`dir_up` 深度 0/1/2、行命中测试坐标边界；
- **T4**：C4 `MapInfoPaneState` `set_map_path`＋200ms 防抖边界（`t=1200` 抑、`t=1201` 触发）＋`clear`＋`.w3i` 解析成功与 `UNKNOWNMAP_*` 回退；
- **T5**：menuflow 屏 5 端到端流程——语料 Skirmish 屏装配→合成地图树装载→点击 `MapListContainer` 选行→触发 `MapInfoPane` 填充与高亮/图标 quad 发射→双击目录进入子目录→Backspace 返回上级→双击地图触发 Play 承载路径。

## 未决项（沿留 E-0317）

- ① `MinimapImage` `FUN_6f294f60` 动态小地图预览贴图生成体；
- ② `FUN_6f76e060` 认证状态判定与 `FUN_6f702cd0` 完整 MPQ 校验体；
- ③ `TeamSetup` 槽位列表（`CPlayerSlot`）动态联动。

## 实现范围

- `crates/war3/src/glue/maplist.rs`（C1–C4 状态机、表常量、行呈现器、`MapInfoPaneState`）
- `crates/war3/src/render/frameui/widgets.rs` + `crates/war3/src/render/frameui.rs`（`MapListRowOverlay` 渲染发射）
- `crates/war3/src/menuflow/{maplist,runtime,mouse,window}.rs` + `crates/war3/src/menuflow.rs`（屏 5 运行态、点选/双击/Backspace、Overlay 渲染与测试）
- `crates/war3/tests/menu_maplist_e0316.rs`（同步 C1 偏好基址 `0x42` 勘正）
- `crates/war3/tests/menu_maplist_ui_e0317.rs`（新验收套件 T1–T5）

## 提交范围与剩余验收项

- 本次为地图列表基础接线的阶段提交。收尾修正 headless 测试的输入来源与 `fontraster` 路径的垂直居中枚举。
- C1/C2：还需将回选滚动对位接入运行期首可见行，并验证条目超出首屏时的浏览和命中。

## 验证结果（2026-12-02 实跑全绿）

- `menu_maplist_ui_e0317`：**5/5**（T1–T5 全过，含真语料 `Skirmish.fdf` 点击选行/安静期立载+200ms 连点防抖/选中底框与图标 quad 发射/双击进入子目录/Backspace 返回上级/双击文件 Play）
- `menu_maplist_e0316`：**5/5**
- `menuflow::tests`：**30/30**（含新加 `skirmish_maplist_ui_click_descend_backspace_and_dblclick_play` 与更新基址后的 `skirmish_maplist_pref_load_and_play_carries_map`）
- 同域回归：`menu_options_widgets_e0315` 6/6、`menu_nav_e0270_e0271` 9/9、`glue_cases_skirmish_e0229` 16/16、`game_client_menu` 11/11、`menu_all_screens_seq_e0306` 5/5、`menu_timer_wallclock_e0270` 5/5、`evidence_index_format` 5/5
- `cargo check --workspace --all-targets` EXIT=0；`cargo check -p war3 --features fontraster` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 34.07s）。

- C4：还需将 `MaxPlayersValue`、面板字段与 `TeamSetup` 可见态同步到对应帧，并完成原版字符串资源查表。现有集成断言覆盖状态值和图标发射。
- 目标哈希核对一致：`War3.exe` `487622df…5e0f2`，`Game.dll` `e04d1716…0c3a`。本次仅运行仓库测试及编译。
