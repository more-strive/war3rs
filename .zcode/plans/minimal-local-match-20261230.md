# 通用本地开局：最小地图握手

## 认领、证据契约与验收输入

- 范围：`game_client/local_match.rs`、本地完成报告接缝及定向测试。聊天与区域事件归其他窗口，不改。主工作树开发，无原版运行、attach、REA job、视觉判断或全量验证。
- 目标：自建两 USER 槽、标准装载屏、独立 config/main 标记脚本的最小地图，经正常 Play handoff 与直接载图装配入口取得可走时会话、脚本本地玩家号 0，并保留错误槽与重复完成报告的拒绝。
- 基准实算：War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，与 E-0001 一致。
- 证据：E-0342 K2 `6f280690/6f282510` 的带解码、容量和玩家投影门；K3 `6f2cdba0/6f30ecf0` 报告和满进度分离；M 两路 Booty Bay 描述符、25B 带与槽 0；N 区分 W3I 声明、录像带、入口活动带；E-0344 P5 的单参与者 PID 1、会话 4→6→7、完成位 0→0x10001。合成语料只验证已有契约适用路径，不视作原版自定义地图运行证据。
- 输入/预期：最小图保留已证非固定两槽配置（flags & 0x64 == 4，玩家号集合 0/1，无模型或 preset）；0x10→0x1b 后 STATE_3、WorldInitialized、game_ms=0；错误报告槽 1 不入队，槽 0 经 0x23/0x08 只入队一次 0x1c；消费帧 PLAYING/0ms，下一 25ms 帧游戏钟 >0。Booty Bay 两路沿用原哈希回归。DotA 两路只记录脚本完成、WorldInitialized/0ms 和结构化阻塞。
- 查公共项目录与 O-2/O-3/O-4/O-5/O-8：复用 `ChainScriptStore`、`load_script_unit`、`GameSetupSlots`、`decode_slot_record_band`、`SlotRecordBand`、`LocalStartClient/Router`、`LocalReadyEdge`、`LoadingScreenRt` 和 `WorldAssemblyStepper`；不新增测试二进制、不搬运行期模块。最小 W3I 的写法参考 `menu_chatroom_teamsetup_e0321::build_synthetic_w3i`，测试私有 MPQ 写侧参考 `game_session_e0212::synth_mpq/Encryptor`（查 `tests/common` 未有公开写侧；读侧复用 `CryptTable`）。HM3W 外壳依 E-0229/`battle_hero_misc_e0308::synth_map`、W3E v11 依 E-0212/`parse_w3e_terrain` 写序自建 33×33 平面，W3I 描述符 32×32；W3I/JASS 也全部自建，无复制原版地图或行为脚本。安装资源仍从基准安装只读硬链接使用。

## 输入边界与后续接口

- 描述符：`LocalMatchSetup::load` 从 `war3map.w3i` 的 `pre_408` 取宽高；从 `load_script_unit(...).map_descriptor_checksums(...)` 取地图校验；地图相对路径、`LOCAL_GAME`（安装资源 `GlobalStrings.fdf`）与 `WorldEdit` 进入原有 0xb8B 描述符构建器。`0x30..0xb0` 是编码 statString，尾两 dword 为容量门 12 与 mode1|map-presence8 的合成旗值 9。合成图断言路径 `Maps\Corpus\MinimalLocal.w3m`、32×32、creator 和两入口原有 adv_flags 差异。
- 玩家映射：W3I 仅提供声明，不能直接当网络占位。复用 `GameSetupSlots::occupy_default_local_slot`、`computer_occupy_tail_arm` 与 relay；本图活动带两条，capacity=2、layout=0，PID 1→net slot 0x80→脚本玩家 0。经 `install_slot_record_band` 后 `GetLocalPlayer` 返回玩家 0 句柄，`GetPlayerSlotState` 返回在局值 1；不靠 `--local-slot` 猜实际身份。
- 完成报告：菜单标准 `LoadingScreenRt::bind_completion_slot`＋case1 block D 的一次性报告，与直进 `LocalMatchLoading::synchronous_report` 汇入 `WorldLaunch::submit_loading_completion`。`LocalReadyEdge` 核对本地玩家槽与 NetClient stage6，0x23 发端置 bit16，0x08 回执置 bit0，全员后仅一次 0x1c 入队。错误槽 -1/1/12 不入队且保留加载对象；成功后对象消耗，重复报告返回 false。
- 后续窗口从正常世界装配产物的 `WorldLaunch.driver` 取会话与 `script_local_player_slot()`；本次有效本地号为 0，ready 消费帧进入 PLAYING，下一时间输入 25ms 首次推进游戏钟。聊天、区域事件各自维护源侧输入，本窗不写这些模块。
- 阻塞沿用 `SetupError::{CustomLoadingScreen,UnsupportedLayout,InvalidData}` 与 `code()/detail()`、`LOCAL-MATCH-BLOCKED` 日志；本次不扩宽未经证据支持的布局，也不额外合成 ready 记录。已有链路能处理最小图时只增加验收，不为制造代码差异改生产行为。

## 未决项与交付边界

- 自定义 loading model/preset：来源 W3I `u32_448/cstr_44c`、CLoading `+0x1e4`；需两入口实际预算/完成发端（K3/P5），最小负例为非空 `LoadingScreen.mdx` + 两 USER 槽。继续结构化拒绝，不用标准分支冒充自定义装载屏。
- 非固定两槽以外：来源 config 后 CGameWar3 玩家 getter/收集序、NGS `+0x44/+0x74`、活动会话 `+0x1f4` 槽带及 NetClient PID 链；最小负例为 `[0,1,2,3]` 或间隔 `[1,7]` 的 USER 声明。W3I 不能单独给出网络占位/最终 team/race/controller，保留阻塞。
- 原版首个有效完成调用点、投影相对 config 的精确时点仍沿 E-0342 K3/M 与 E-0344 P5，不宣称原版一致性验收完成。

## 实现与验证

- 新增 bin 内测试模块 `minimal_local_map_tests.rs`，挂到已有 `world_build::tests`，不新增 Cargo 测试二进制（O-3/O-8）。两条测试分别覆盖完整握手与四种结构化拒绝；复用现有生产行为，`local_match.rs` 和加载完成接缝无需修改。
- 最小图：两个入口各跑分阶段装配与同步 `launch_world`。`fixtureStage=2` 证 config→main 完成；本地槽 0/PID 1、会话 STATE_3、0ms；错误槽 -1/1/12 不开门，正确完成只入队一次 0x1c，重复提交 false；ready 帧进入 PLAYING/0ms，时间戳 25ms 的首个走时帧实测 game_ms=15。自定义模型、四槽、间隔槽、玩家号 12 分别得到 `unsupported-loading-screen`、`unsupported-slot-layout`、`unsupported-slot-layout`、`invalid-data`，两入口选项均拒绝。
- `cargo test -p war3 --bin game_client minimal_local_map_tests -- --nocapture`：2 passed；`cargo test -p war3 --bin game_client local_ready_product_entries_three_maps -- --nocapture`：5 passed（Booty Bay 两路继续走时，Lost Temple 保留布局阻塞，DotA 兼容观察见下表）。均设置 `WAR3_REQUIRE_DOTA_CORPUS=1`，不以跳过代替验收。
- `cargo check -p war3 --bin game_client`：成功，现存 bin 警告 12 条，本任务文件无新警告。共享 `target/debug` 两次因 `document_features-*.dll` 被占用而 LNK1104，未改构建配置或结束外部进程；后续检查与测试统一用项目内 `CARGO_TARGET_DIR=target/minimal-local-match-20261230` 成功。
- E-0342 `probe_e0342_start_records.py --check`：191 个 PE 字节窗和 3 个 cb2 派发项通过；E-0344 `e0344_local_player_chain.py --check`：摘要重算同哈希 `5cc4f94a…7c3d43`。仅消费库内 raw 与已有解析器，零 REA job。
- 菜单正式点击链 `cargo test -p war3 --lib e0338_entry_skirmish_play_loadchain_acceptance -- --nocapture`：1 passed；标准装载屏 `cargo test -p war3 --lib loading_hold::tests -- --nocapture`：3 passed。触及的两个 Rust 文件 `rustfmt --check` 通过；`git diff --check` 通过。
- 日志：`.local/minimal-local-match-20261230/{minimal,product-entries,check,menu-entry,loading-hold}.log`。合成地图及安装硬链接在测试析构中清理，测试源码保留重建方法。全量未跑（多窗口令）；本次不宣称可见窗口或原版一致性验收完成。

### DotA 观察（与合成图验收分开）

样本 `testdata/DotA v6.83d.w3x` SHA-256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`；沿用 E-0342 N 身份白名单和原有产品装配回归，未注入 ready/玩家带。

| 入口 | 脚本实际停点 | 会话/走时实际停点 | 可辨认原因 |
|---|---|---|---|
| 菜单 Play handoff | config/main 完成，main 创建 tavern `n008` | WorldInitialized，session NONE，0/25ms 输入游戏钟均 0，无 0x1c | `unsupported-loading-screen`，W3I 声明 `LoadingScreen.mdx` |
| `--map` 同步装配 | config/main 完成，main 创建 tavern `n008` | WorldInitialized，session NONE，0/25ms 输入游戏钟均 0，无 0x1c | `unsupported-loading-screen`，W3I 声明 `LoadingScreen.mdx` |

此阻塞在自定义装载屏检查先返回，不代表槽布局已证；十槽入口活动带、玩家投影及有效完成发端仍按上节待补。

## 本地帧命令队列接线

- 目标为自建两槽地图上的通用本地帧传输。窗口命令格已调用 `submit_unit_order`。窗口和无头入口共用的 `push_frame_audited` 目前只有调用者显式供给时才装配出站队列。
- 范围为 `game_client/local_match.rs`、`game_client/frame_run.rs` 和本页配套的 bin 内测试。复用 `SlotRecordBand`、`decode_slot_byte`、`OutboxFlushSpec`、`FrameDriver::push_frame` 和已有合成地图，不新开测试二进制。已核 E-0001 基准哈希、公共项目录及 O-2/O-3。
- E-0342 M/E-0344 P5 提供已登记本地会话与 PID 到槽的关联。E-0219 刀16 提供记录帧和批次结构，E-0231 事实 H 提供帧内消费接缝，E-0210 提供接收门。原始引用为 `evidence/raw/out-20261113021335-e0219d16-a-ade0bac0-5gi5.json` 和档内 M/P5 所列样本。进程内批次以已登记的本地 PID 为键，这是宿主内部约定。原版发送者键解析和单位订单许可来源仍待核，沿用现有命令泵门。
- 验收要求为开跑前及无本地已匹配玩家时保留队列，开跑后一个批次提交一次，重复帧无重发。通过测试显式供给许可，再核合成移动订单的目标写入当前选中单位。分别断言命令入队、接收门结果及目标记录。
- 两种产品入口的合成图验证了各发一次。缺省许可下 `RealtimeGate` 拒绝且位置未变。显式许可下发送者为槽 0，命令泵发射并写入目标。诊断运行观测 `Intake=Accepted`、`LoaderApplied`、速度 `(270,0)`，但 300 ms 帧推进后运动时钟仍为 0，位置仍为 `(128,128)`。`ClientHost` 未供给 `WorldTickHost::cgameui_present`、`cgameui_258_zero` 和 `timer_batch_gate_3c`，这些门默认关闭。运动推进依赖 E-0231 事实 G 与 E-0342 C2/D3/E1 所列读数来源。诊断日志 `.local/local-order-loop/movement-diagnostic.log`。
- `cargo test --offline -p war3 --bin game_client minimal_local_map_tests` 2/2，`cargo test --offline -p war3 --bin game_client local_ready` 8/8，`cargo test --offline -p war3 --test motion_chain_e0250` 3/3，`cargo check --offline -p war3 --bin game_client` 通过，现存 bin 警告 12 条。共享目标目录 `LNK1104` 后改用仓库 `target/local-order-loop` 完成验证。日志在 `.local/local-order-loop/`，全量未跑（多窗口令），未运行原版或进行人工窗口操作。

## 正式对局订单许可

- 目标为正式菜单 Play 和 `--map` 的本地玩家订单经过默认命令泵并到达目标记录。范围为 `netcmd` 的每批发送者读数、`world_entry` 的消费接线及本页配套测试。单位行走时钟仍按本页上一节的 E-0231/E-0342 依赖跟进。
- 基准文件 SHA-256 实算与本页 E-0001 两值相同。E-0210 刀 G、E-0219 刀 16 下的 `evidence/raw/out-20261113023847-e0219d16-b-b940pump-owgn.json`：槽 0 泵在 `0x6f30881d..0x6f30882b` 将解析出的发送者交给 `FUN_6f1c3330`，以返回的玩家对象调用 `FUN_6f30e460`。E-0213 `evidence/raw/out-20261112083723-e0213k-winflag-tick-3oak.json` 与 Game.dll `0x6f30e46d..0x6f30e483` 对拍：读取该玩家 `+0x270==1` 及 `+0xf0` 状态格 `==0`，双真返回放行码 0。`+0x270` 复用 E-0342 K2/N、E-0245 的槽带投影，`+0xf0` 复用 E-0255/E-0333 的 `PLAYER_STATE_OBSERVER` 和现有观察者标志。命令泵上原 `env+0x270` 注释中的对象应为发送者玩家。
- 验收输入为两入口已完成装载的两槽合成图、槽 0 发送点目标订单。读数 `PLAYING + OBSERVER=0` 时命令只发一次并写入目标。观察者或槽离场时返回 `RealtimeGate` 且保留目标。缺少发送者玩家映射沿用既有门输入；仍经单位族和作弊族的独立强弃门。通过公共项目录查 `SlotRecordBand`、`decode_slot_byte`、`TickExecCore` 的槽/观察者读面与 `CommandPump` 判序，复用既有测试入口。零新 REA job，原版实时门余下分支及 `+0x2a8` 等其他门的写站不纳入本次改动。
- 实现：`world_entry/drive.rs` 在帧内回流消费点将批次发送者映射到脚本玩家，读取当前 `slot_states` 和 `PLAYER_STATE_OBSERVER`；状态格缺席时读 `TickExecCore::player_observer`。`netcmd/chain.rs` 按批次供值，`netcmd/pump.rs` 保留实时门后的独立强弃带及调用方显式 `GateEnv`。HUD 的 `PS_OBSERVER` 复用脚本域常量。
- 两条产品入口均以默认接收门消费合成图标准步兵 `hfoo` 的 `0x11` 移动订单。首次放行与恢复在局后放行均只消费一次、写入请求目标；观察者标志、显式非零观察者格及离场各返回 `RealtimeGate`，保留前一目标。测试使用地图脚本放置及正式装配的单位，无手动挂接运动链。实际位移依赖上一节所列运动时钟，本轮验收到目标写入。
- 定向验证：`minimal_local_map_tests` 2/2，`local_ready` 8/8，`entry_cmdqueue_e0231` 9/9，`input_cmdqueue_e0174_e0210_e0219` 18/18，`netcmd_pump_e0210_e0178` 5/5。`cargo check --offline -p war3 --bin game_client` 和 `cargo check --offline -p war3 --lib --no-default-features` 通过。`git diff --check` 通过；`tick_exec.rs` 仍有基线中 `slot_record_band` 再导出的排序差异。日志见 `.local/local-order-loop/player-order-permission-*.log`。全量未跑（多窗口令），使用无头测试验证。
