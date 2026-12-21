# 对局顶部 HUD 消费窗 2026-12-21

## 目标与边界

仅改顶部栏、其对话框输入、地图覆盖和对局 HUD 必要调用。原有控制台拼接、分轴缩放、世界与购买逻辑归原模块。多窗主树，不跑全量、不打包。只消费库内证据，无 REA 新 job、启动原版、attach 或视觉验收。

## 行为契约与验收输入

- 已核 testdata/WarcraftIIIFrozenThrone 下 War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2、Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a，均同基准。DotA v6.83d.w3x f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c。读完入口七档（大索引与轨道流水全文程序检索）。
- E-0209 CAM-EV3 T7、E-0333 S6.56 与 R649。槽 1/7 各四分辨率按 ConsoleUI.fdf 顶带五片、ResourceBar.fdf 三图标、UpperButtonBar.fdf 四钮锚比对。E-0183、E-0130、E-0337 EV2 A.vt-suffix-skin（CCustomSkinData 0x6f021fa0）地图域 war3mapSkin.txt，E-0246 取串、E-0209 R343 C4。按地图 [FrameDef] 同名键覆盖顶部文案，[CustomSkin] 同名键覆盖资源图标，空值与缺键分开。仅处理实际地图档，跨战役合并未证。安装档反向首中 War3Patch、War3xLocal、War3x、war3。原始资源复核用仓内 probe_e0333n_hud_present_ev2.py、probe_e0042_uidref.Mpq（地图偏移 512），产品 MapArchive。地图 Skin 1869B SHA256 85b45f07426b637e8831a57cd97bde024884fe6fc41e78f8529276bcbeabb227、Misc 1758B 75d1a959a5ca1469df1531eb3837f1b5abc61f2fb031bcc4d61d7a3068a55ab8。预期 KEY_QUESTS/QUESTS、UPKEEP_NONE、两图标及提示随图变化，未覆盖保留安装档。
- E-0255、E-0333 H1–H9、C1–C6。逐帧以本地槽的 TickExecCore 为准，黄金/木材格式 %u、人口站读使用/供给/上限，维护站按使用量查表。脚本改值与购买成功应在下一帧读到扣后值，缺格不补零。检查悬停、离开及模态拦截。
- E-0209 FUN_6f398340、6f3a0af0、6f356ac0，E-0335 INPUT-EV4、E-0174 键码。复读 raw *e0209g-producers-followup*、*ev59-c-upperbutton*、*e0209g-simplefamily*、*ev-p2-huddyn-b* 的 content[].text.normalized_result。按装配顺序 Menu/Allies/Quests/Chat 事件 0..3 对应 +228/+238/+240/+23c，键 308..30b 顺序 Quests/Menu/Allies/Chat。已有 UpperRoute 语义名与装配顺序冲突，以帧名、点击参数、热键及槽交叉核对，不改旧公共枚举。Quests 构造禁用，启用写站需核。仅同钮按放激活，离窗或失焦清按态，模态不向后传鼠标/键盘。
- E-0193 CTimeOfDayIndicator 0x6f3844e0、E-0313 E1、E-0213、E-0311 Q1–6。时间只读世界日夜域，面板只读实际活动句柄、显隐、折叠与行列。scripts/war3map.j SHA256 2419cc4a7ebff0ef833acea42179bc78cce71c97e1087d7b5d9b6aeb364d9933 含 CreateQuestBJ、SetFloatGameState、SetTimeOfDayScale、SuspendTimeOfDay、MultiboardSetTitleText。war3map.wts SHA256 3d3420c6f8febaa5135c5bdda02c8736937a81df204a99cb91d5c8e33983b156。无运行态不由脚本文本推导当前值。

## 开工未决

时钟模型时间到序列/屏锚、面板动态锚/行高、独立对话框根锚、任务按钮启用写方、维护提示税表、地图脚本实际运行到达性待核。禁止替用结果框居中偏移、预设时间或模拟玩家值。


## 实现范围
- 顶部控制台与皮肤：新增 `game_hud/upper_skin.rs` 解析地图 `war3mapSkin.txt` 的 `[FrameDef]`/`[CustomSkin]`（WTS 展开），覆盖顶部字符串域及资源条 `LumberIcon`/`SupplyIcon` 图标；`game_hud/first_frame.rs` 在 `ResourceBarFrame` 遍历中应用图标替换，并接入顶部控件与时钟指示器；复用既有 ConsoleUI/ResourceBar 顶带布局与分轴缩放（`emission.rs` 新增 `xy` 几何与文本发射入口）。
- 顶部功能按钮：`game_hud/upper_dialog.rs` 建模 `UpperDialog`（Quests 0x240、Menu、Allies 0x238、Chat 0x23c），以 FDF 帧矩形与 ESC 宿主定位按钮并支持 Quest/Log/Alliance/Chat 对话框文本发射；`game_hud/upper_button_draw.rs` 按 `upper_enabled` 与悬停控件发射顶部四钮；`bin/game_client/match_menu.rs` 接入 F9..F12 热键（Quests/Menu/Allies/Chat）、鼠标命中/按放激活/拖离取消、模态期间拦截背景输入/关闭非顶栏面板，并保留面板 1（游戏菜单）与关闭行为。
- 资源条数据：`bin/game_client/session_hud.rs` 通过 JASS `Player`/`GetPlayerState` 站读本地槽黄金、木材、人口与上限（缺格不补零），将资源文本/图标/悬停提示接入 `station_frames` 与 `emit_layout`，购买及脚本改值后下一帧读取；`game_hud/emission.rs` 的 `resource_text_at`/`frame_text_quads_at` 支持按比例发射。
- 昼夜时钟：新增 `game_hud/time_indicator.rs`，从皮肤 MDX 解析 `TimeOfDayIndicator` 静态四边面（仅已证静态单面/单层/无动画），按模型界标发射；`HudRuntime::sync_clock` 只读世界日夜域，复用 `softfloat` 按驱动速率/`game_ms` 外推并处理 `SuspendTimeOfDay` 暂停、`SetFloatGameState(2)` 改时与 `EVT_TIME_WRAP` 回绕，分类昼夜状态。
- 地图自定义信息：`HudRuntime::sync_quests`/`quest_view` 只读任务板运行态并向顶部按钮提供启用态；`install_board_strings` 将地图 WTS 注入任务板；多面板/排行榜只保留已证数据容器读取，未新增未证绘制几何。
- 接线：`bin/game_client/world_build.rs` 在创建 HUD 后加载地图皮肤并在 JASS 车道建立后注入任务板字符串；`windowed.rs` 每帧同步时钟、任务视图与资源条；`main.rs` 注册 `top_hud_tests`；`game_hud.rs`/`bind.rs`/`esc_menu.rs`/`mapload/wts.rs` 为最小接入；`game_hud/tests.rs` 修复既有 `SelectedEntityFace` 测试夹具缺 `obj/attrs` 字段导致的 lib 测试编译错误。
- 无需新取证补开发（2026-12-21）：`game_hud/upper_dialog.rs` 抽出 `first_quest_for_view`，按 E-0311 Q1 `0x6f3a8050` 先在候选集过滤 `ENABLED∧DISCOVERED` 再选首项（修正原 `DISCOVERED` 过滤位于 `min_by_key(REQUIRED)` 之后、未发现必选任务遮蔽后续可显示任务的问题），`sync_quests` 复用；`bin/game_client/match_menu.rs` 对齐 E-0209 C4 CSimpleButton 状态机——Pushed 在光标移出按钮后保持至释放/离开/失焦，释放离开不激活、移回同钮释放激活，禁用按钮不进入 Pushed 且不吞按下；`top_hud_tests.rs` 增禁用 Quests 点击与拖离/移回用例及 E-0313 E1 时钟边界（回绕归零、时钟回退覆盖外推、`session_paused`/`paused_flag_22bc`/令牌缺席保持、暂停中源时间变更优先）；`game_hud/tests.rs` 增任务视图资格单测。

## 复用模块与证据
- 复用：`game_hud` 既有帧解析/发射（`first_frame`、`emission`、`esc_menu`、`upper_button_draw`）、HUD 资源与文本读面（`session_hud::domain_snapshot`/`station_frames`）、`fontraster` 文本、FrameUI 几何（`esc_host`、`layout_px_rects_xy`）、`cmd_prices`、`world_runtime/fx_env::daynight` 驱动与 `softfloat`、X 皮肤 `profile::parse`/WTS、`match_menu` 菜单模态框架。
- 证据：E-0209（CAM-EV3 T7、ConsoleUI/ResourceBar/UpperButtonBar 帧与事件）、E-0333（S6.56 顶带与资源条、H1–H9/C1–C6）、E-0337 EV2 A（`war3mapSkin.txt` 地图域）、E-0313 E1（`CGameState` 时间片、`SuspendTimeOfDay`、驱动速率、`EVT_TIME_WRAP`）、E-0255（资源条格式/维护/悬停）、E-0193（`CTimeOfDayIndicator`）、E-0235（指示器 bounds/缩放）、E-0213、E-0246、E-0311 Q1–6（任务板/多面板数据容器）、E-0174/E-0335（键码与输入）。未新开 REA job。

## 验证结果
- `WAR3_REQUIRE_DOTA_CORPUS=1 cargo test --offline -p war3 --bin game_client top_hud_dota_play -- --nocapture`：1 passed（槽 1/7 均跑；顶部字符串域与地图 `[FrameDef]` 对拍；时钟初始读数与源 `time_of_day` 位等；逐帧软浮点外推/暂停/恢复/改时/改速；回绕/时钟回退/暂停旗标/令牌缺席/暂停中源改时边界；`SetPlayerState` 与真实购买前后资源文本；禁用 Quests 点击、模态拦截、F9–F12 与鼠标按放/拖离/移回；四分辨率按钮归一化几何、指示器四边面与四钮增量=5、CustomSkin 图标进入绘制表且无缺失纹理）。
- `cargo test --offline -p war3 --bin game_client`：24 passed；`cargo test --offline -p war3 --lib game_hud::`：55 passed（含 `quest_view_requires_enabled_and_discovered`）；`cargo test --offline -p war3 --lib doodad_map_inherits_only_verified_model_fields`：通过。
- 定向回归（可写临时目录 `TEMP=<repo>/.local/tmp-test`，因宿主 `D:\Temp` 拒绝写盘）：`hud_console_layout_e0209_e0333` 5/5、`hud_console_tex_e0209` 5/5、`hud_emission_wiring_r340` 2/2、`hud_emission_wiring2_r342` 4/4、`hud_sources_wiring` 7/7、`hud_row_selector_wiring` 3/3、`game_hud_e0209` 8/8、`game_hud_session_e0255` 7/7、`game_hud_render_e0209` 2/2、`game_hud_world_e0209` 3/3、`hudframes_e0209` 13/13、`hudframes_cgameui_e0193` 3/3、`render_world_hud_combined` 4/4、`hud_selection_state_e0333` 3/3、`hud_backdrop_e0255` 5/5、`hud_coccup_e0264` 18/18、`battle_hud_e0333` 30/30、`battle_hud_e0333b` 12/12、`battle_hud_e0333c` 16/16、`battle_hud_e0333d` 18/18、`battle_hud_e0333e` 15/15、`battle_hud_e0333f` 12/12、`battle_hud_selinfo_e0333` 13/13、`battle_hud_tip_chain_e0333o` 12/12、`battle_fx_env_e0313` 8/8、`battle_fx_env_e0313b` 8/8、`battle_fx_env_e0313c` 6/6、`battle_fx_env_e0313d` 12/12、`worldclock_e0231` 13/13、`game_client_menu` 11/11、`game_client_menu_mouse` 9/9、`world_scene_e0249` 6/6。
- 已知既存失败（非本窗文件，工作树未改）：`battle_quest_board_e0311::bridge::string_domain_boundaries` 12 passed / 1 failed；`string_result` 已在旧提交 `12dc79721` 改为未命中时 intern 运行期串，而测试仍断言 `MultiboardGetTitleText` 返回结构化拒（`crates/war3/tests/quest_board_e0311/bridge.rs:402`），归其域窗处理。
- `cargo check --offline -p war3 --bin game_client` 通过（9 既有警告）；`cargo check --offline -p war3 --bin game_client --features fontraster` 通过（1 既有警告）。全量未跑（多窗口令）。

## 未决事项
- 时钟模型时间到序列/屏锚（`6f3b5ed0` 序列选择器）未证：只发射已证静态四边面，不以静态图冒充旋转球或任意采样序列。
- 多面板/排行榜绘制几何（`MultiBoard.fdf` 重算 `0x6f3c0140`）、动态锚/行高/展开折叠与列表布局按 E-0311 仍阻塞；当前仅消费数据容器与任务视图，不新增未证绘制。
- 独立对话框根锚、联盟编辑与网络发送、维护提示税表、地图脚本实际运行到达性未证；任务按钮启用写方按 E-0311 已证 `CreateQuest`/`FlashQuestDialogButton` 两路接线（`quest_board_natives` 调用 `QuestBoardState` 写站），证据未列其它写方、不推断；`GoldIcon` 在 DotA `war3mapSkin.txt` 无 `[CustomSkin]` 覆盖项，仅按实际地图档处理。
- 仅验证本地玩家槽站读与顶部界面；小队/盟友共享资源、跨战役皮肤合并、真实窗口交互端到端与性能未验收。
