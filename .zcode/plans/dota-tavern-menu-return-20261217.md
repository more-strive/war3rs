# 2026-12-17 对局报障修复

## 目标与证据契约

- 酒馆。E-0323 OPENING-A 事实 B 记载 12 座酒馆各自的类型、坐标、颜色和 `buildings\other\Tavern\Tavern` 模型引用。E-0250 增补五 C11 / 增补六 C22 规定由 `war3map.w3e` 提供地图域，放置站在域内钳制并写回。E-0212 的地形读体 `FUN_6f72ee70` 由现有装载器消费。验收输入为 DotA v6.83d 从菜单 Play 装载，预期 `main` 后及 8 帧内 12 座活性酒馆的现行位置逐位等于脚本，并核查实际渲染列表。朝向的独立 JASS 转型缺口沿 E-0211 增补 K⑥。
- 退出对局。核对 E-0340 增补十五 `FUN_6f3520f0` 的 `0x309` 分支、E-0209 上栏菜单、E-0167 / E-0192 的 `EscMenuMainPanel.fdf` 与 `FUN_6f39fd80`、E-0177 / E-0126 的结算屏 `SetScreen(12)` 和退场族 `FUN_6f2e2790`。验收输入为局内菜单的实际按键和按钮事件，预期经过对应的终局路径再回主菜单，并可再次开始对局。
- 基准已核对。War3.exe `487622df…e0f2`，Game.dll `e04d1716…0c3a`，地图 `f7bbaad8…140c`，与在档值一致。原始依赖为地图 `war3map.w3e`、`scripts\war3map.j`、四安装 MPQ 与 `evidence/raw/out-20261112061106-e192a-esc-cases-d5eg.json` 等既有输出。本窗口只消费已有证据。

## 实现范围

酒馆呈现面（消费 E-0323 OPENING-A B、E-0250 增补五 C11/增补六 C22、E-0212）：

- `game_session/load.rs`：`LoadPolicy::MENU_PLAY`＝基文件 `war3map.w3i`＋`war3map.w3e`——菜单 Play 交接会话带地形，地图域矩形随会话供给，负坐标不再被钳到 0（缺口①修复面）。
- `objdb.rs`：`unitui_for_map`＝地图嵌套 MPQ `Units\UnitUI.slk` 覆盖带解析（E-0098/E-0130），缺成员回落安装带；`MAP_BAND_WINNER`＝胜出档为地图档的非安装索引语义。
- `entity_store.rs`／`entity_store/battle.rs`：脚本单位与地图预放置实例 ID 域分离（`for_script_units` 高位基 `1<<31`；`index_of` 统一换算，状态层/战斗槽全部改走）。
- `script_runtime/tick_exec.rs`：脚本单位仓走 `for_script_units`。
- `bin/game_client/world_build.rs`：装配期地图 UnitUI 带接 `UnitModelTable`（酒馆模型路径 `buildings\other\Tavern\Tavern`）；新增场景验收测试 `dota_menu_play_submits_twelve_taverns_to_the_scene`（菜单 Play 装载→12 酒馆 draw 位置逐位等于脚本、开镜视锥内断言）。
- `bin/game_client/windowed.rs`：对局帧循环逐帧 `world_state()` 快照→`update_script_units` 提交场景（既有接线，本窗维持）。
- `game_hud/bind.rs`：`EscMenuBackdrop` 独立绑定（E-0167④，39 帧表外单独构造）。

退出对局面（消费 E-0340 增补十五、E-0209、E-0167/E-0192、E-0126/E-0177）：

- 新 `game_hud/esc_menu.rs`：EscMenuMainPanel 三面板呈现＋按钮几何与快捷键（fdf `ControlShortcutKey`）＋文案发射（GetStringTables）。
- 新 `bin/game_client/match_menu.rs`：F10/Esc 开合与面板 0→1→2→3 导航（E-0340 `FUN_6f3520f0` 0x309 分支、E-0167 Esc 内路由）；「结束对局」＝`Exit::Match`、「退出程序」＝`Exit::Program`（E-0340 `FUN_6f3a56d0`）；模态期吞输入。
- `windowed.rs`：MatchMenu 事件接管＋菜单/文案 quad 发射＋`should_return_to_menu`/`window_handle`。
- `bin/game_client/phase.rs`：world→menu 同窗回程（`advance_world`：`finish_windowed`→复用 `suspended_menu` 或重装配→`show_match_score`；菜单→世界沿用既有交接并保存菜单相位）。
- `menuflow/window/handler.rs`＋`phase.rs`：`attach_window` 外提＋`show_match_score`（E-0177 `FUN_6f391f50`：回结算屏，同窗同事件循环）。
- `menuflow/runtime/pump.rs`：ScoreScreen OK case 0xd→`ExitSentinelWritten(12)`→切主菜单（E-0126/E-0177 `FUN_6f2e2790`）。
- `menuflow/tests.rs`：`score_screen_ok_returns_to_main_menu`。

## 验证结果（实际输出）

- `cargo check -p war3 --all-targets`：EXIT=0，零错误；5 条警告全在不触及旧件（`glue/evtrt/opttabs.rs`、`menuflow/mouse/focus4_tests.rs`、`render/drawpass.rs`，非本窗引入）。
- rustfmt `--edition 2021 --check` 触及 18 件：CLEAN。
- **定向/新套件未跑**（用户令 2026-12-17：只验证编译修改的内容）——场景验收测试、menuflow 回程测试、缺口 A 忽略位（`dota_tavern_positions_in_menu_play_lane`）均未实跑；全量未跑（多窗口令）。

## 未决项（沿留移交）

1. 两新测试与缺口 A 忽略位解除：待套件实跑窗口逐个执行后解除。
2. 缺口 B（朝向实参 int→real，E-0211 增补 K⑥）沿留。
3. 画面呈现与按键交互实跑读数未取（酒馆实际像素绘制、ESC 菜单点击/快捷键）——须客户端实跑（他机或用户手动配合）。
4. 回主菜单后「再次开始对局」整链（菜单 Play 二次交接）未实跑验证。
5. ESC 菜单文案 quads 走 `l10n` 字符串表在场门（absent=零发射如实），实跑读数未取。

## 账目

- 触及 18 件产品/测试件＋`docs/DOTA_STATUS.md`（酒馆呈现行缺口①改写、退出行部分接通、§8 追加本刀记录）＋本记录。
- EVIDENCE.md/TRACKS.md 索引、各 parity 台账、docs/evidence/*.md 零触碰（纯消费窗；DotA 样本线沿 DOTA_STATUS＋任务记录记账，前三刀同口径）。
- 他窗在途件零触碰零卷入：SPECEFF6-W（`spell/effect.rs`、`spell/mod.rs`、`effect_body.rs`、`flag_getters.rs`、`battle_spell_effectbody_e0310_tail.rs`、speceff6 记录）、DOTA-LANE 探针遗留（`dota_lane_probe_tmp.rs`）、BATTLE-DEADVT-EV 新件（`probe_battle_deadvt_ev.py`＋摘要）、BLOBFILE 陈旧工作树伪影 M 面（三台账/e0211/e0302/e0310/tr-audio/tr-battle/tr-render/render-mtx14-ev 摘要——纯删除差核实为零新增）。

## 报障续核

- 用户附图记录进局画面与原版仍有较大差距。本次读取范围为代码、已登记原始证据和测试读数。整屏差异继续受地形与悬崖绘制、开局 HUD 显隐、初始选择和命令卡接线制约。`SCENE-CLIFFBAND` 对真实地图记录了 2233 条装配和发射审计，窗口端旗为 `presented=no`。这条日志只证明该渲染路径的实现缺口。
- `cargo test -p war3 --features 'render fontraster win32' --bin game_client dota_menu_play_submits_twelve_taverns_to_the_scene -- --nocapture`（`WAR3_REQUIRE_DOTA_CORPUS=1`）：1 通过。试验先因漏掉窗口端的地面高度采样而错误判定视锥，补齐 `set_camera_ground_z` 和首帧 `camera_step_dt(0.0)` 后，确认 12 座酒馆的全部平面坐标及视锥断言通过。测试止于 CPU 绘制清单。
- 同二进制套件定向 `esc_match_menu_uses_live_fdf_button_rectangles`（严格语料）1 通过。可解析上方菜单、结束游戏、退出任务按钮的实际 FDF 命中区域，按顺序命中得到 `Exit::Match`。
- `cargo test -p war3 --features 'render fontraster win32' --lib score_screen_ok_returns_to_main_menu -- --nocapture`：1 通过。结算屏 OK 按钮派发 case `0xd`，实际输出 `SCREEN-SWITCHED from=12 to=2 path=match-score-exit`。
- 上述验证未打开客户端窗口。窗口回程和二次开局、GPU 像素、局内菜单实际出字仍待验。全量未跑（多窗口令）。
