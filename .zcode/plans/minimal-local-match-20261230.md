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

## 正式本地开局回调与单位位移

### 点单消费接入行走

- E-0250 事实 I/K：`6f216530` 读取点单的订单 ID 和坐标，经 `6f680620` 接单，移动 ID 为 `0xd0012`。增补六 C18/C20/C21 与 E-0261 B/D 给出 `6f03d3e0` 下单、`6f118440` 建簇和 `6f03d790` 位置读穿，单位行走无需弹道施加。核对 raw `out-20261117044022-e0250-c4-observers-queue-pi9h.json` 与 `out-20261117090049-e0261-b5-bf8c.json` 的规范化结果（含 `6f03d3e0` 调用方 `6f5def20`）。
- 正式本地 GameReady 激活后，在两个现有点单排空点共用 `push_point_order`、逐员目标修正、零速/移除/放弃门，并将通过门的校正坐标交给 `UnitWalkRuntime::issue_move`。该订单只启动行走链，入口、JASS 和客户端快照复用现有位置读穿。其余宿主沿用既有消费，`0x10` 仍仅审计。正式窗口菜单在装配时声明持有 Glue，成功开局只布防一次。
- 验收：标准两槽合成图在两个入口均以步兵 `(128,128)` 向 `(384,128)` 发单，检查接单记录、行走激活及递增的 X，核对入口、脚本及快照位置，确认无弹道装载。受观察者与离场门拒绝的命令不得启动新行走订单。半径完整实参、真正的多成员簇、`Agile+0x80`、暂停/恢复及未接入 `0x10` 的立即单仍属未决面。

### 开局回调与时钟
- 目标：合成标准两槽地图从菜单 Play 或 `--map` 正式开局后，以默认许可消费移动订单，由帧内运动批推进单位位置。范围为 `game_client` 本地开局宿主、`world_entry` 记录流派发接缝、菜单装载屏清退及本页配套验收。基准 SHA-256 实算与本页 E-0001 两值一致。
- E-0342 B1/E-0231 游戏生命周期交接，raw `out-20261225044840-job_e0342j_localpath-6n5j.json`：`6f2848d0` 成功尾 `6f284a72..a93` 订阅 `0x4009007f → 6f284c60`。`6f2f7850` 解析 0x1c 后先调 `6f310900` 后发布类键。回调 `6f284c9a` 自注销，`6f284c9f` 校验事件 `+0x10==0`，`6f2ee6b0(1)` 清退 Glue，`6f34f3a0(1,0)` 取 CGameUI，`6f284cc4` 调 `6f3551a0(1)` 安装三键。`6f3098d0` 调用时 `EDX=EDI`，用 `ChainEvent::pump_slot` 承载；成功启动订阅、通知、清退、安装是独立步骤。菜单宿主在当前产品满条帧门后消费报告和 ready 帧，发出通知后同一帧交接动作完成清退及安装。直进入口无活动 Glue 屏，回调内直接装三键。
- E-0193 raw `out-20261113162841-e0193a-cgameui-frames-oc3e.json` 的 `6f34a139` 写 `CGameUI+0x258=0`。E-0231 事实 G、raw `out-20261114141032-e0231p-handlers-body-tib1.json` 的 `6f34d3d0` 读该字段，E-0342 C2/D3/E2 固定本构建 `mgr+0x3c==0` 极性及 AsyncIdle 增量来源。正式本地开局供给受支持的未暂停读数；`+0x258` 的暂停写处理仍需与 `6f30c230` 参与者查询、恢复发起者读数和 UI `+0x260` 写链配套实施，以免当前拒绝暂停的宿主卡住运动。`--timer-clock` 的诊断域独立。
- 查公共项与 O-2/O-3/O-5/O-8，复用 `ChainEvent` 键/槽、`TickRuntime::register_tick_handlers`、`Screens::clear_glue_screen`、`AudioDirector::stop_screen_music`、`motion_due_batch` 和 `unit_position`。`SessionChannel` 只按键通知且不承载注销和泵槽，当前由本地启动宿主独占的订阅状态承载该回调。CGameUI 回调虚调、偏好槽 `0xc` 以及 ready 尾暂停/离场支仍待独立消费；生命周期退出后既有 driver 拒绝继续推进。
- 输入/预期：世界初始化、报告入队与诊断 ready 不直接安装三键；正式队列分发触发一次安装，非零泵槽先消费订阅但不安装，菜单清退先于安装。首次移动从 `(128,128)` 指向 `(384,128)`，帧推进后步行钟为正且单位沿 +X 位移，行走 provider 和客户端使用的 `unit_position` 一致。观察者、离场及重复批次继续按已有断言回归。

### 实现与验证

- 两入口的合成图在初始化、报告入队时均未安装三键。首次 GameReady 分发后只安装一次，菜单分支先执行清退回调。非零泵槽消费订阅，诊断 0x1c 不注册。首个 25 ms 输入帧游戏钟为 15 ms。
- 菜单 Play 与 `--map` 的分阶段及同步路径均以默认许可消费 0x11；首单后 300 ms 采样窗口结束时，行走钟约 0.325 s，步兵由 `(128,128)` 移至 `(202.24794,128.001)`。Y 轴沿用 E-0250 C19 直线回归的 0.0503 容差。行走 provider、入口、JASS `GetUnitX/Y` 与客户端快照坐标逐位相等。每个放行批次只启动一个行走订单，受观察者或离场门拒绝的三个批次未启动新订单，弹道装载计数为零。
- 定向测试共 81 例通过：`minimal_local_map_tests` 2/2，`local_ready` 8/8，`tick_runtime_e0231` 35/35，`frame_driver_e0231` 10/10，`motion_chain_e0250` 3/3，`motion_walk_e0250` 8/8，`motion_wire_e0250` 7/7，`melee_parity_e2e_b8` 4/4，`loading_hold::tests` 3/3，`e0338_entry_skirmish_play_loadchain_acceptance` 1/1。时钟集成测试的双编译根补用库的 `script_runtime`，修复既有区域跟踪钩类型引入后缺失的路径。
- `cargo check --offline -p war3 --bin game_client` 与 `cargo check --offline -p war3 --lib --no-default-features` 通过。Cargo 使用 `target/local-order-loop` 和 `WAR3_REQUIRE_DOTA_CORPUS=1`。日志在 `.local/local-order-loop/{motion-minimal,walk-*}.log`。全量未跑（多窗口令），原版未运行，正式菜单接缝以无头测试验证。DotA 自定义装载屏仍返回 `unsupported-loading-screen`。

## 正式本地开局的地图通行数据

- 认领正式本地新局的 WPM → JASS 通行格网装配和既有格网读写点。目标为菜单 Play 和 `--map` 在 `main` 看见地图 `war3map.wpm` 的静态阻挡、可清位并再次查询。复核本页 E-0001 两个基准哈希，查 E-0212、E-0250、E-0298、E-0314 和 O-3/O-5。零新 REA job，零原版运行或 attach。
- E-0212 A2、E-0211 J3 定位 config 在装载核，地图初始化在世界启动，先于 main。E-0298 事实①⑥及 `out-20261119110615-e0249w-final-d49q.json` 的 `FUN_6f02f680` 原始规范化反编译证明 MP3W 的魔数、版本读序、行主序以及六个高字节 OR 分支。`out-20261119110529-e0249v-wpmread-6x4b.json` 确认 `0x6f02f859` 属该体。E-0250 增补十八与 `out-20261212164340-ev21-a-worldrun-7abl.json` 定位 `[mgr+0x24c]+0x1c == mgr+0x238` 的网格对象关联。E-0314 T2 使用该查询格网，高位阻挡返 true、Set true 清位、越界返 true。
- 两入口复用地图档 `ChainScriptStore::read_map_file`、`parse_wpm_grid`、会话 W3E 摘要、`terrain_rect_input` 和 E-0250 C11 的量化四界。WPM 维度取 `(W3E 宽高−1)×4`，格距 32。位映射和渲染共用单源，运行时低 24 位用原有空覆盖链哨兵。只装配正尺寸、有限原点和相符尺寸的 MP3W。缺席、损坏、图像候选或不匹配时保留原有产品状态，输出未安装原因。`Path.tga`、异尺寸 MP3W 的引擎实际编排、读档、足迹覆盖、查询 B 和行走的同格消费留待后续。E-0328 `SetBlight` 与 E-0278 荒地写链消耗通行域，格网读写和半径写入钳制统一用该域。区域事件与地表角点域不在认领范围。
- 合成 33×33 W3E 使用非零且不对称的原点，配 128×128 WPM。`main` 对一格初始 WALKABILITY 阻挡、相邻可通行、地图界外及清位后状态取样，并核对同格其他阻挡位保留、地图荒地位读取和新荒地写入。两入口的分阶段及同步装配均需通过，保留既有订单许可与位移回归。

### 实现与验证

- 装载核期复用地图档句柄读 WPM，世界启动成功后、`main` 前解析并安装 `PathGrid` 和量化地图域。`mapload::wpm_byte_pathing_flags` 由原覆盖层符号下沉，渲染再导出保持既有调用点。MP3W 解码拒绝零尺寸，保持版本字不校验及截断拒绝。地图通行域供现有地形通行 native 和荒地桥使用。
- 菜单 Play 与 `--map` 的分阶段和同步装配共四次通过合成图验收。`main` 读出阻挡、邻格与界外极性，清步行位后格字 `0x15ffffff`、飞行仍阻挡，荒地位可读取和写入。步兵均由 `(128,128)` 移至约 `(202.24786,128.00081)`。Booty Bay 实际加载 `768×384` WPM，走时回归通过。Lost Temple 与 DotA 分别报告槽布局和自定义装载屏阻塞。
- 定向回归 109 例通过：`minimal_local_map_tests` 2/2，`local_ready` 8/8，`battle_terrain_widget_e0314` 8/8，`battle_blight_core_e0278` 45/45，`battle_player_trig_geom_e0327` 7/7，`battle_misc_ui_flow_e0328_bridge` 14/14，`motion_walk_e0250` 8/8，`motion_mapdomain_e0250` 11/11，`render_terrain_overlay_wpm_e0298` CPU 6/6。`local_ready` 中三图 5 例另复跑取得安装日志。`cargo check --offline -p war3 --bin game_client` 与 `--lib --no-default-features` 通过。日志 `.local/local-order-loop/wpm-*.log`。`git diff --check` 通过，`rustfmt --check` 仅报 `main.rs` 模块排序和 `mapload.rs` 中 `map_checksums` 两处 HEAD 已有差异。全量未跑（多窗口令），覆盖层 GPU 两例未跑，原版未运行。

## 正式本地对局的逐单位单格通行

- 认领 `motion_wire` 的有效单位数据供给、世界入口的单格通行读面和既有最小本地地图回归。基准 E-0001 两个哈希复核与本页相同。已查公共项目录与 O-3/O-5，复用 `UnitObjDb::{standard_field,effective_field}`、`movetp_mapping`、`path_block_mask_field`、`pathing_cell_of`、`PathGrid::cell_passable` 和运动链单位挂接账。地图格网仍由 TickExecCore 持有。
- E-0250 C25/C32、`e0250j-pathclose-asm.txt` 的 `6f667c10/6f668700/6f03f590/6f115390` 与同源 emu Sec 5d：生效 `UnitData.movetp` 决定当前查询的掩码，foot 为 `0x02000002`，fly 为 `0x04000004`。E-0229 X-1/U-1 的标准带及 `.w3u` 覆盖链用于解析原型与自定义单位。`out-20261212164340-ev21-a-worldrun-7abl.json` 的 `6f1072b0` 确认查询 A 借用 E-0298 的 WPM 格对象，E-0314 T2 的 JASS 写入更新同一数组。
- 必验输入：标准步兵和从步兵派生、在 `.w3u` 改为 fly 的单位查询同一格；装载后 JASS 首先清 WALKABILITY，两者分别可通行及阻挡。第二次脚本写入置 WALKABILITY 并清 FLYABILITY，结果应互换。边界格域外返回不可通行；缺地图格网、无效坐标或未解析单位无查询结果。菜单 Play 和 `--map` 均需走正式装配。保留默认订单许可和既有实际位移回归。
- `6f1135e0` 的节流、非零半径档的邻位扩展和查询 B 尚未形成可接到正式帧推进的契约。C24 的 legacy 航点切换是工程承载，保持正式订单沿既有目标行走。本刀验收止于读取搜索器的一格，动态足迹、半径扫格和重寻路继续待接。

### 实现与验证

- 正式对象库装配时解析 `UnitMetaData` 的 `umvt`，复用 `UnitObjDb` 应用 `.w3u`。世界入口按运动链实体键取当前单位类型并在 JASS 共用的 `PathGrid` 上执行 `cell_passable`。地图格网缺席或单位类型不可解时返回 `None`。坐标转格前检查有限性及 W3E 量化四界，避免极大坐标回卷命中地图格。
- 菜单 Play 与 `--map` 的分阶段、同步装配四次均通过。同格先为步兵通、飞行单位阻，脚本置步行阻挡并清飞行阻挡后变为步兵阻、飞行单位通。Booty Bay 的低层装配测试确认缺 WPM 时不会读缺省格网。既有许可及位移回归通过，步兵仍由 `(128,128)` 移至约 `(202.24786,128.00081)`。
- 定向测试 72 例通过，`minimal_local_map_tests` 2/2、`local_ready` 8/8、`battle_terrain_widget_e0314` 8/8、`motion_mapdomain_e0250` 11/11、`motion_pathclose_e0250` 19/19、`motion_pathfind_e0250` 9/9、`motion_walk_e0250` 8/8、`motion_wire_e0250` 7/7。`cargo check --offline -p war3 --bin game_client` 与 `cargo check --offline -p war3 --lib --no-default-features` 通过，触及 Rust 文件 `rustfmt --check` 通过，`git diff --check` 通过。全量未跑（多窗口令），零原版运行、attach 或新 REA job。
- 日志见 `.local/local-order-loop/unit-pathing-{minimal,ready,runtime,client,no_default}.log`。

## 正式本地对局的单位碰撞半径

- 认领正式对象库到行走 provider 的碰撞半径供给，以及现有两入口和晚装配回归。复核 E-0001 两个基准哈希。已查公共项目录及 O-3/O-5，复用 `UnitObjDb` 的生效行、`map_unit_ids` 和 `collision_to_radius90`，在已有多入口测试中扩展断言。
- E-0250 事实 AW/C32。原始指令见 `e0250i-pathev-asm.txt` 的 `6f676e80..6f676eac`，通过虚表 `+0x168` 取 collision，以 `1.0` 为下界，交给 `6f03f100` 换算。`e0250j-pathclose-asm.txt` 的 `6f656bab` 读记录 `+0x19c`，`e0250j-pathclose-emu.txt` Sec 5e 钉住除以 32 的位型。`6f10c64b` 写 `[P+0x90]`，`6f115330` 的路径上下文输入与到达半径 `[P+0xb0]` 各自独立。
- 按 E-0003/E-0130 生效序，用库内 `probe_e0250j_pathclose.py` v1 的 MPQ/SLK 解析复读 `War3Patch.mpq` 首命中成员。`Units\UnitMetaData.slk` SHA-256 `4794cd724d1769cacab9a80c925d4df17a6514477d92815d5549d8e56b9a66a5`，行 `ucol → collision / UnitBalance / unreal`。`Units\UnitBalance.slk` SHA-256 `ab1a8cfbebcb2abe68535b170117730726249c5fafef15c13695400d4b0a3327`，`hfoo=31`。地图对象覆写依 E-0229 X-1/U-1。
- 验收：标准步兵半径为 `31/32`，自定义飞行单位覆盖 `ucol=48` 后为 `1.5`，原型农民覆盖 `ucol=0` 后按原版下界得到 `1/32`。首次接单、帧推进保留碰撞半径和默认到达半径，延迟安装对象库时回填原已挂单位。未供给值保留未解析状态。实际邻位扩展、查询 B、重算调度和航点推进沿留。
- 对象数据依赖：E-0229 I-1/I-2 的 raw `out-20261114000303-e0229i-mod-entry-s4xa.json` 确认类型 2 的读写调用为 `6f0527b0/6f0527d0`。E-0319 的 `e0319q8e-ev5-static.txt` 与 E-0250 的 `e0250g-agile-asm.txt` 确认读体复制 4 字节浮点位型，E-0340 增补二十五①钉 `unreal` 基类旗为 2。现有 `objdata` 解析器区分 `real` 与 `unreal`，两路需要在 `UnitObjDb` 和 `game_session::object_merge` 的有效值层共用浮点承载。以小数 `ucol=48.5` 检查有效值及实体模板，保留辅对未决及来源、覆盖顺序规则。

### 实现与验证

- `objdata` 将类型 2 读为 `Unreal(f32)`，对象库与合入模型复用浮点有效值。正式装配在标准 `UnitBalance` 行与 `.w3u` 覆写之后钳制并换算 `collision`，运动链对账向已挂单位和新挂单位供给半径。
- 菜单 Play 与 `--map` 的分阶段和同步入口共四次通过。标准步兵、自定义飞行单位和原型农民的半径分别为 `31/32`、`1.5`、`1/32`，首次移动后步兵的碰撞半径与 `0.8` 到达半径仍符合预期。Booty Bay 在供给对象库前以 `None` 表示未解析，供给后读出有效半径，同一单位在 108 帧抵达目标。
- 定向测试 95 例通过。`minimal_local_map_tests` 2/2、`local_ready` 8/8、`motion_pathclose_e0250` 19/19、`motion_pathfind_e0250` 9/9、`motion_walk_e0250` 8/8、`motion_wire_e0250` 7/7、`objdata_e0229` 15/15、`objdb_e0229` 4/4、`objdb_record_replace_e0229` 5/5、`object_merge_e0229` 7/7、`world_entities_e0229` 6/6、`game_session_objdata_e0229` 5/5。晚装配回归另复跑并确认实际到达日志。
- 客户端及 `--lib --no-default-features` 的 `cargo check --offline` 通过，触及 Rust 文件的 `rustfmt --check` 与 `git diff --check` 通过。日志见 `.local/local-order-loop/collision-*.log`。全量未跑（多窗口令），无头验证，零原版运行、attach 或新 REA job。

## A* 邻位扩展的四档碰撞半径

- 认领 `motion_pathfind::{grid,astar}` 的整数搜索邻位扩展与已有 `motion_pathfind_e0250` 回归。复核 E-0001 基准双哈希，查公共项目录和 O-3/O-5，复用 `classify_radius_tier`、`PathGrid::cell_passable` 及现有节点缓存、堆和松弛逻辑。正式对局接线依赖后续航点和重算契约。
- E-0250 C25/C26 的 `e0250h-walk-asm.txt`：`6f0f74b0` 在 `0x6f0f759c..0x6f0f75e0` 按 `0.5/1.0/1.5` 分档，`6f0f7ec0` 依分档调用八邻扩展。E-0261 `out-20261117085621-e0261-b-3le7.json` 的 `batch_decompile` 十体全部有效，包含 `6f0f7ff0/8110/8240/8370`，提供四组原点偏移与边长 `(1,3)/(2,4)/(2,5)/(3,6)` 及每个邻位的清位掩码。E-0250 `out-20261117044933-e0250-c11-sites-walk7-ig3z.json` 的 `6f0f5460` 伪码与档内汇编相符，从 `(x-offset,y-offset)` 顺序走上、右、下、左四边，角只查一次。四档单次扩展分别查询 8/12/16/20 格。
- 验收输入为单次扩展预算和中央起点，在每档分别放入角格、边格或环内格阻挡，核对分配邻位、槽位顺序、边界拒绝、半径临界前后和查询次数。继续运行既有零档三条真字节父链，保留原 `search_cells` 与 `build_waypoints` 的零档入口。新增入口仅执行带半径的整数搜索。
- 航点未决：E-0250 的 `6f1123b0/6f1137c0/6f112890` 与 E-0261 的 `6f1125b0` 带有截断、B 索引推进及四档方环扫。正式对局替换试验瞄点接口前，需核对 `6f0f5cc0/f5f20/f6260/f65c0` 各臂与查询 B 的输出、重算/节流和失败返回对走路帧的作用。`6f1135e0 → 6f0f4860` 第 5/6/7 参按 E-0250 勘正 39 分别为 `[C+0x9c]` 掩码、`word[C+0x84]` 预算和 `[C+0xb4]` 半径。既有 `min(radius,0.5)` 试验阈值无原版验收向量。

- 实现：四档共用 `PathGrid::ring_blocked_mask` 与单格通行读取，`Pathfinder::search_cells_with_radius` 按 provider 半径选环和掩码，保持八邻节点分配次序。正式对局的移动瞄点仍取订单目标。
- 验证：`motion_pathfind_e0250` 10/10（含既有三场景真字节父链）、`motion_pathclose_e0250` 19/19、`motion_walk_e0250` 8/8、`motion_wire_e0250` 7/7、`local_ready` 8/8、`minimal_local_map_tests` 2/2，共 54 例。客户端与 `--lib --no-default-features` 的 `cargo check --offline`、触及 Rust 文件的 `rustfmt --check` 和 `git diff --check` 通过。日志在 `.local/local-order-loop/radius-expansion-*.log`。全量未跑（多窗口令）。未运行原版、attach 或提交新 REA job。

## 正式对局航点扫描与重算证据

- 认领 E-0250 扫描、航点截断和返回状态的静态取证，范围与输入见 E-0250 增补二十九。核对基准双哈希，复用 E-0250h/E-0261 的调用与线扫证据，以及 `probe_e0250e_cells.py::Img` 的 PE 映射。
- 拟行扫描使用 A 查询器，四档同格范围为 1/4/9/16 格。地形阻挡写空项，单位冲突调度保留候选计数。航点截断在距离平方小于或等于原版软算的 `0.49²` 时进入。重算节流状态 2 经逐帧门停速；获准但无法完成的搜索仍可交付已写的部分路径。
- 后续：用原版真图核对 B 的初始化、比例/距离及格行状态，同时逐帧对照 A/B 索引、瞄点和速度。当前正式对局瞄点仍沿用移动订单目标，A* 父链向量继续只覆盖搜索层。
- 验证：静态脚本 `--write` 与 `--check` 一致，各检查 25 个函数体、5 张跳表、10 个分支指令。`cargo test --offline -p war3 --test evidence_index_format` 6/6 通过，`git -c core.whitespace=cr-at-eol diff --check` 通过。未运行原版、attach 或提交新 REA job。全量未跑（多窗口令）。

### Booty Bay 绕障对拍输入

- 目标为 E-0250 增补八、二十九尚缺的查询器 B 真图状态与 A/B 切换帧。使用 `1.27.0.52240 en-US`，按文首哈希校验 `War3.exe`、`Game.dll`。他机窗口模式运行隔离副本，按 `evidence/harness/remote-pkg/probes/README.md` 的本批只读探针许可与回收要求执行。
- 固定地图 `war3.mpq → (2)BootyBay.w3m → war3map.w3e / war3map.wpm`。复用 `e0212d15-parse-w3e-w3i.py` v1 的 `open_map`、`parse_w3e` 及 `probe_e0130_mpq_effective.py::Arch`。外档 SHA-256 `0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c`，地图 `6955c5d27403e8cf82c7b8d14d872395cab21fc8768583d5cac344dfc0cd1b0d`，W3E `3e7529c3d633ff6f55fb50c9dd0b8583e5ac89945c32d56882f74f695e62900d`，WPM `526ae0d7ca710c4207e2dea8d06519a35aec38a5878080de1e0bc8a38a51a8f6`。原点 `(−12544,−6400)`，格心为原点加 `(32x+16,32y+16)`；WPM 头 `MP3W,0,768,384`，读址 `0x10+y×768+x`，步行阻挡位 `0x02` 依 E-0298 事实⑥与 E-0250 事实 AW。
- 选玩家 0 的地面农民，先移到 `(172,249)` 格心附近（世界 `−7024,1584`），实记位置后各跑一次 `move`。直行对照目标用 `(169,249)`（`−7120,1584`）。绕障目标用 `(172,238)`（`−7024,1232`），直线的 `x=172, y=240..247` 八格均为 `0xca`。静态复核 `y=249, x=134..172` 及绕行折线 `(172,249) → (169,249) → (169,238) → (172,238)` 的沿线格心各自 3×3 邻域均清步行阻挡位。折线用于确认地形上有绕行空间，原版航点以实测为准。重采前检查活动足迹及实际起止格。
- 保存地图装载后的 B 格对象 `[B+0x1c]` 尺寸、`+0x64/+0x68` 原始位型与距离场，以及 B 自身 `[B+0x3c]` 指向的 12 字节格行记录（`6f112479..6f1124ed`、`6f111950`）。从接单前到到达采集游戏帧号、单位实际位置和速度、A/B 计数与下标（`C+0x50/+0x70/+0x74/+0x78`）及有效数组内容，保留 `word[C+0x84]`、`C+0x88/+0x94/+0x98` 和 `pf+0xd0`。用帧号校验同帧读数，缺帧或采样跨帧均标明。调用瞬时返回与输出瞄点若未被采样捕获，保留为未观测项，可在取得同帧输入后用真字节执行台补核。若单单位样本全程 `B.idx=0`，则该样本仅能验证 A 航点切换和 B 的装载态，B 多段切换另需实际取得 `0<B.idx<B.count` 的样本。
- 当前结果为静态解析已核实起止格、阻挡和绕行空间。原版运行样本尚缺。正式对局仍以订单目标为移动瞄点。
