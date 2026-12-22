# 本地对局 GameReady 与默认走时

## 目标、基点与输入

用真实 DotA v6.83d 的槽 1 和槽 7 检查菜单 Play 与直接进图，区分会话创建、脚本初始化、就绪记录、时钟补给、定时器和资源投影。本轮基线 HEAD `63ac7ad79`，其祖先包含前序 `65296c281`（已用 `git merge-base --is-ancestor` 核对）；本轮只消费已登记证据。

| 输入 | 实测 SHA-256 |
|---|---|
| `testdata/WarcraftIIIFrozenThrone/War3.exe` | `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` |
| `testdata/WarcraftIIIFrozenThrone/Game.dll` | `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` |
| `testdata/DotA v6.83d.w3x` 与安装根 `Maps/DotA v6.83d.w3x` | `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c` |

二进制与 EVIDENCE 基准一致，地图与 E-0212 及 `dota-init-resources-20261222.md` 一致。

## 开码前契约和验收

- E-0211 J3、E-0212。地图档顶名 `war3map.j` 缺席，`scripts\war3map.j` 长 3,169,637 字节。复用 `ChainScriptStore`，地图档优先，安装档回查顺序为 Patch、Local、X、war3。两路均要求 `config` 先于 `begin_world`，`main` 在世界装配后运行一次，两站完成码均为 1。菜单最小会话快照为 `no-source`，直接入口为 `scanned`。
- E-0231 事实 D/F/G/H、跳表增补。消费 `0x1c` 记录走 `0x6f30a428 → 0x6f2f7850 → 0x6f310900`，合法状态 3 且 kind=1 时打开 PLAYING 走时门。截断载荷走解析错误，其他 kind 不推进状态。单条记录在后续帧不能被再次消费。显式重复记录仍可送到回调，同态转移不会再次开门。以已有 `chain_live_e0231` 加测，沿用 `WorldEntryChain`、`ChainRecord` 与现有宿主。
- E-0338 G2/G3、E-0229 面2⑤⑧、E-0335 PANELDEEP-EV。装载屏槽55完成通知为 `0x4009007e`。已知测试面板 `0x6f285080` 发射 `0x4009007f`，且本地启动体 `0x6f2848d0` 注册同键观察者 `0x6f284c60`。这两处分别证明通知发射和观察者注册，尚缺正式本地会话将 kind 和记录头送入 `0x1c` 队列的链路。
- 默认矩阵只提供帧输入。缺少就绪记录时，四组世界均应完成启动并保留 `WorldInitialized`，无 GameTick，游戏时间保持 0，脚本定时器无推进。独立诊断明确标注 F3 或记录输入、有限缓冲信用和定时器读数，并分列帧时间、游戏时间和定时器读数。
- E-0245 §2、§6。验证本地 JASS 句柄和指定槽投影，`GetPlayerSlotState` 只可读取已经供给的 `[player+0x270]` 对应值。代码沿用 `TickExecCore.player_states` 和 HUD 快照。观察黄金写入实参、槽及编码值，现有缺格单列。地图声明槽数只用作装载元数据。
- 复用目录检查覆盖 `docs/CONVENTIONS.md`、`tests/common`、`tests/dota_lane`、`frame_driver` 和 `world_entry`。生产侧行为须等记录、命令补给、定时器读数及槽映射的各自契约闭合。本轮先为消费站补回归，并校准产品诊断对证据范围的描述。

## 原始材料与入口追踪

- E-0229 面2⑤⑧、E-0338 G2/G3 及 EV5。菜单通过 `menuflow::runtime::pump` 的 Skirmish Play 分发，执行装载请求登记、GameStart 观察者布防并产生 `PlayHandoff`。无头和窗口托管分别在 `game_client/main.rs` 和 `game_client/phase.rs` 接收交接，`WorldAssemblyStepper` 共用。窗口的 `MenuWindowPhase::set_world_ready` 是装配完成与装载屏放行输入。原版槽55尾段 `0x6f2bd99c` 读 `FUN_6f30f560`，再在 `0x6f2bd9a3` 处按 `0x4009007e` 通知开局，属于观察者通道。复读 `evidence/raw/out-20261210083615-e0338c-7e-senders-g1-registry-0qwr.json`、`out-20261210083903-e0338d-final-adjudication-pfy5.json` 及 `evidence/summaries/e0338-loadchain.txt`。本地启动体尾注册 7f 和测试面板发 7f 的机器读数在 `evidence/summaries/e0335-paneldeep-ev.txt`。
- E-0211 J3、E-0212。菜单的 `LoadSession::from_play_request(..., LoadPolicy::MENU_PLAY)` 只预读 w3i，直进的 `LoadSession::new(..., LoadPolicy::default())` 预读脚本。两路之后共享 `script_bootstrap::ChainScriptStore`、`install_and_boot_config`、`WorldEntryChain::begin_world` 和 `run_main_at_world_start`。复读 `evidence/raw/out-20261114051033-e0211j-c-thunk-f3e8.json` 的 main thunk 及会话调用者、E-0212 raw j `out-20261112090953-e0212j-chainup2-gskv.json`。地图成员用 `probe_e0212_scripts_j.py` v1 与 `probe_e0130_mpq_effective.Arch` 复读，`scripts\war3map.j` SHA-256 为 `2419cc4a7ebff0ef833acea42179bc78cce71c97e1087d7b5d9b6aeb364d9933`。
- E-0231 跳表从 `0x6f3098d0` 分到 0x1b 的 `0x6f2f7a40 → 0x6f310990`，以及 0x1c 的 `0x6f2f7850 → 0x6f310900`。复读 `evidence/raw/out-20261116084011-e0231n-live-close-oakd.json`、`out-20261116084121-e0231n2-live-close-bytes-jfrq.json`、`out-20261116084210-e0231n3-live-close-callsite-m5s5.json` 的结构化结果及 `evidence/summaries/e0231-worldstart-event.txt`。现有 `push_command_record → ChainHostBridge::walk_event_records → drain_chain_events` 能摘取记录。0x1b 路由把启动请求交给 `service_world_start_request`，现有产品组合根则从装载成功直接调用 `begin_world`，不走这条记录驱动启动路径。0x1c 路由写走时门所读的记录槽 0。两个正式入口都没有本地 0x1c 入队生产者。
- E-0231 事实 D/G/H 与 TIMER-EV3。帧时间戳经 headless 固定 25ms 或窗口 `ClientApp::frame` 送入时钟泵。时钟泵在 [env+0x278] 的状态允许且信用足够时，按 25ms/turn 消耗命令缓冲，每个 GameTick 加 5 个游戏毫秒。产品 `ClientHost::command_chain_step` 是有限诊断信用兜底。GameTick 再经管理器 [`DAT_6fbb82bc`+0x38] 读门消费脚本定时器。堆 `+0x48` 已知 ctor 的初值来源和间接维护微壳，正常对局读门和取值仍需跟到实际宿主。当前 `ClientHost::timer_gate_38` 仅镜像显式 `--timer-clock ts`。
- E-0245 §3/§6、E-0255。复读 `evidence/summaries/ev-p2-initbase-bodies.txt` 的 `0x6f1e3fe0` 槽读取和 `evidence/raw/out-20261116152958-ev-p2-initbase-callees-xt6p.json` 的 `0x6f1cbea0` 编码写站。产品 `WorldEntryChain::install_script_lane` 将显式本地槽交给 `MapHostState.local_slot`。CNetSession 记录的门态槽 0、[env+0x610] 的记录 latch、地图槽与脚本 `slot_states` 属于不同字段。地图参与状态的写方和映射待证。HUD 经 `WorldStateSnapshot.player_states → session_hud::domain_snapshot → station_value` 从同一帧取值。

## 黄金分支

同一地图成员中，`main` 第 93329 行直接调用 `Z91`。第 8438–8444 行按两队槽各自调用 `T3I`，之后才用 `4375/ZB1` 或 `4375/ZA1` 写金。第 3150–3157 行的 `T3I` 先检查 `GetPlayerSlotState == PLAYING`，通过后检查 `GetPlayerController == MAP_CONTROL_USER`。在默认会话里本地句柄可以正确解析而槽状态 getter 缺席读 EMPTY，足以解释这条已定位的 `main` 写金分支为何被挡住。该分支发生在 `main` 内，现有证据未建立“补一条 GameReady 就会补上已越过的写金”的因果。其它写金站仍以实际执行审计为准。

## 独立取证任务

在 `D:\code\GameCode\war3rs` 的独立取证窗口追踪本地 Skirmish Play 与 `-loadfile` 的开跑生产链。开工读 AGENTS、PROJECT、EVIDENCE、TRACKS、CONVENTIONS、COLLABORATION 及相关轨道，按证据库去重，Git 操作前跑 `python -I scripts/window_stage.py sentinel --fix`。校验 `testdata/WarcraftIIIFrozenThrone/War3.exe` 与 `Game.dll` 和 `testdata/DotA v6.83d.w3x`，预期哈希分别为 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 和 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。只在现有证据确有空洞处复用共享 REA spool 做静态取证，使用 `D:/tools/rea-snapshots/rea-job.mjs`。该任务登记证据和未决项，无行为码、无 War3.exe 启动或 attach、无全量测试、无 worktree。

1. **开跑记录生产与时序**。正向从 E-0338 的菜单 `0x6f2da110 → 0x6f2c3160 → 0x6f2856d0 → 0x6f282fc0`，补查 `0x6f2bd99c → 0x6f30eda0 → 0x6f311ae0` 的宿主虚槽及实际去向。直接入口从 `0x6f287510 → 0x6f281330` 成功尾的 `0x6f281680 / 0x6f281460 / 0x6f282b40` 起查。汇合候选 `0x6f2847f0 → 0x6f1c2330`，并看其余两调用站 `0x6f1c2b15`、`0x6f2c6d9d`。反向从 `0x6f3098d0` 跳表 `0x6f30a428` 及记录抽取 `0x6f307980`、记录出链 `0x6f312dc0` 的配对写侧向上查，最终定位 0x1c 入队者、首 dword 取值、泵旗/槽/队列、就绪时点相对 `config`、世界启动和 `main`、失败及重复完成分支。另核对 E-0335 的 `0x6f285080` 测试面板和 `0x6f284c60` 本地观察者与正式流程有无因果边。
2. **本地回合补给与时间**。从 `0x6f30c8c0 → 0x6f14cd40 → 0x6f30ff00`、`0x6f310f20` 和 `0x6f310f50` 继续追 `0x6f30ade0` mode 1 及 0x1e/0x1f 生产站。预期给出本地信用首帧来源、补给量、挂起和枯竭门、首个 GameTick 的原始字段。独立追 `0x6f34d430 → 0x6f02efc0` 的门写方、`0x6f02ef61` 时间量子和 `0x6f036da0/db0/dc0/dd0` 及 `0x6f02c836` 的族读数。预期分清管理器钟槽、堆值、GameTick 载荷及帧时间，记录步进量和暂停分支。运行期间接调用无法静态确认时，明确止点及可区分分支的观测字段。
3. **本地玩家参与状态**。由 E-0245 的 `0x6f1e3fe0 → 0x6f1d03d0 → [player+0x270]` 逆追进入 `main` 前 EMPTY/PLAYING 的写站，交叉 `0x6f1c3330`、E-0338 `0x6f29d270` 元数据装填和 `0x6f30de80` 槽查询、E-0231 `0x6f309c07` latch 与会话槽 stride 0x304。E-0335 `0x6f284c01` 为 LEAVE 写站，须核对相反生命周期。预期分别给出人类本地槽 1/7、空用户槽、电脑/中立槽的参与状态何时装填、映射所用列和脚本 getter 可读时点。用真实图 `scripts\war3map.j` 第 3150、8438、8442、93329 行复核写金门。证据未闭时列出缺失的写站、输入对象或必须观测的数据，避免把地图声明槽当加入名单。

## 证据库检索与复读记录

开工按限定入口检索 `docs/evidence/{e0211,e0212,e0231,e0245,e0255,e0335,e0338}.md`、`docs/tracks/{tr-glue,tr-battle-flow}.md` 与 `evidence/summaries/`、`evidence/raw/`。检索词 `GameReady`、`0x4009007f`、`0x6f310900`、`GameStart`、`0x4009007e`、`0x1b`、`0x1c`、`PlayHandoff`、`GetPlayerSlotState`、`GameTick`、`timer_gate_38`。命中摘要主要包括 `e0231-{worldstart-event,timerev3-static,timerdomain,tickdownstream,worldrun,wsimsub-ev-static}.txt`、`e0338-loadchain.txt`、`e0338ev3-loadchain-ev3.txt`、`e0335-paneldeep-ev.txt`、`ev-p2-initbase-bodies.txt`；命中原始材料包括 E-0231 的 `out-20261116084011-e0231n-live-close-oakd.json`、`out-20261116084121-e0231n2-live-close-bytes-jfrq.json`、`out-20261116084210-e0231n3-live-close-callsite-m5s5.json`、`out-20261114063754-e0231j-state-writers-zul2.json`、`out-20261114063949-e0231k-setgamestate-callers-p351.json`；E-0338 的 `out-20261210082813-e0338b-gamestart-sites-m3qw.json`、`out-20261210083615-e0338c-7e-senders-g1-registry-0qwr.json`、`out-20261210083903-e0338d-final-adjudication-pfy5.json`；E-0211/E-0212 的 `out-20261114051033-e0211j-c-thunk-f3e8.json`、`out-20261112090953-e0212j-chainup2-gskv.json`；E-0245 的 `out-20261116152958-ev-p2-initbase-callees-xt6p.json`。复读后未发现能把本地 `0x1c` 生产者、正式入队时点、`[DAT_6fbb82bc+0x38]` 正常读数或 `[player+0x270]` 写入方闭合到产品路径的已登记面，保留下列取证任务，不以诊断开关冒充生产链。

## 本轮实现范围

只补消费侧回归、诊断测例、产品诊断文案与任务记录，不改产品走时/就绪/命令缓冲语义，不直接写 `PLAYING`、不伪造 `Live`、不重跑 `main`、不在产品路径暗中开启 `--open-gate` 或 `--timer-clock ts`。

- `.zcode/plans/dota-game-ready-20261222.md`：本任务记录。
- `crates/war3/src/bin/game_client/local_ready_tests.rs`（新文件，经 `world_build.rs` 测试模块 include）：真实 DotA 地图、菜单 Play 与直接入口、槽 1/7 的默认拒绝矩阵及显式标注的 F3/就绪记录/握手注册/定时器诊断输入。
- `crates/war3/src/bin/game_client/world_build.rs`：测试 include；把 `--open-gate` 注释和 `GATE-CLOSED` 文案改为“本地 GameReady 记录供给待证”，删除此前“触发源已闭合”的错误自述。
- `crates/war3/src/bin/game_client/cli.rs`：同步 `--open-gate` help 的待证说明。
- `crates/war3/tests/chain_live_e0231.rs`：在既有 Booty Bay 事件链回归中补缺记录、截断记录、非 kind=1 的负向断言，补“后续帧不重复消费”与“显式重复 `0x1c` 到消费站但不再次开门”的断言。
- `crates/war3/src/menuflow/tests.rs`：新增 `e0338_dota_play_emits_local_handoff`，真实 DotA 地图经菜单点击链发出一次 `PlayHandoff`，请求带门位且不重复交接；拷贝仅在测试临时目录，不改语料。

## 实测结果：两路入口与覆盖层

统一采用真实 `testdata/DotA v6.83d.w3x`、基线安装根、槽 1 与槽 7；默认矩阵输入只有 `FrameInput::tick(ts)`（`ts=0` 及 `25..=6000` 每 25ms）。

| 观察项 | 菜单 Play（槽 1/槽 7） | 直接入口（槽 1/槽 7） |
|---|---|---|
| `config` | 完成码 1，`ret=0 init=1/1` | 同左 |
| `main` | 完成码 1，仅在世界装配后运行一次 | 同左 |
| 脚本来源快照 | `no-source` | `scanned`（经生效归档链读地图内 `scripts\war3map.j`） |
| 会话 origin | `MenuPlay { gate_bit: true }` | `LoadFile` |
| 默认相位 | `WorldInitialized` | `WorldInitialized` |
| 默认帧窗口 | `game_ms=0`，0 GameTick，路由 0，脚本回调 0 | 同左 |
| 默认玩家投影 | `GetLocalPlayer` 解析为本地槽句柄；`GetPlayerSlotState=0`；`raw_gold=None` | 同左 |

默认矩阵中没有任何一路产生真实 `0x1c` 记录，因此四组都停在 `WorldInitialized`；阻塞点是本地就绪记录的生产/入队契约未闭合，不是菜单与直接入口在 `config`/`main`/世界装配上的差异。

诊断分组（均明确写入 `DOTA-DIAGNOSTIC*` 日志，只供观测，不代表产品供给）：

- 显式补 F3 三站与单条 `0x1c kind=1` 记录后，槽 1/7、两路 origin 的帧 0 都进入 `PLAYING`，路由 1 条（`frame=0x1c`）；`game_ms=0`。
- 显式调用 `register_tick_handlers()` 后，仅补帧 25 的时钟：`game_ms=15`、3 个 GameTick，定时器门读数关闭 3 次，无脚本回调（`timer_sec=unsupplied`）。
- 显式 `host.timer_clock=true` 且按帧时间写 `now_sec=ts/1000` 后，槽 1/7 两路在帧 1000/3000/6000 的读数一致：`game_ms=600/1800/3600`，`timer_start=1`，`timer_event=81/239/479`，`actions=5/11/20`。首个非黄金资源写出现在帧 500、`game_ms=300`、记录槽 0、`state=2`（木材）、`argument=-18175317`、`raw=0`。这些数值来自显式诊断补给，不是默认生产链已接通。

实际测试覆盖层：

- 菜单交接层：`e0338_dota_play_emits_local_handoff` 走真实点击链到一次 `PlayHandoff`，未继续跑 `LoadSession`/世界入口。
- 产品入口层：`dota_local_ready_and_clock_inputs` 调用产品 `launch_world`/`WorldAssemblyStepper`，覆盖 `config`→`begin_world`→`main`→默认停机与显式诊断，菜单与直接入口分列。
- 窗口事件/记录流层：`chain_live_e0231` 覆盖 Booty Bay 会话记录流、负向/重复消费、门开与 GameTick 消费；本轮未跑 `windowed.rs` 窗口渲染路径。

## 黄金写入状态

默认四组窗口（帧 0..6000）和显式诊断窗口（帧 0..6000）均未有 `state=1`（黄金）的 `PlayerStateWritten`：`first_gold=None`、`raw_gold=None`；`hud_gold=Some(0)` 来自 `session_hud::station_value` 的本地未写格零回退（E-0255）。最早可定位的阻塞分支仍是 `main` 第 93329 行 `Z91` → 第 8438–8444 行 `T3I` → 第 3150–3157 行先查 `GetPlayerSlotState == PLAYING` 与 `GetPlayerController == MAP_CONTROL_USER`；默认会话 `GetPlayerSlotState` 读 EMPTY。现有证据也没有“补一条 GameReady 就会补上已越过 `main` 写金分支”的因果，且禁止重跑 `main`，故不把两缺口强行相连。上述诊断实际发生的首个资源写是木材而非黄金。

## 验证命令与结果

统一测试环境：`WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 TEMP='D:\code\GameCode\war3rs\.local\tmp' TMP='D:\code\GameCode\war3rs\.local\tmp'`（本机 Bash 沙箱下测试临时目录写盘需要指向工作树 `.local\tmp`）。

- `cargo check -p war3 --bin game_client --tests`：通过（仅既有 warning）。
- `cargo test -p war3 --lib e0338_dota_play_emits_local_handoff -- --nocapture`：1 passed，0 failed（3.64s）。日志确认 `LOAD-REQUEST ... map=...DotA v6.83d.w3x flags=0x200`、`PLAY-REQUEST-REGISTERED ... gate_bit=true`，且 `play_handoff.take()` 后无第二次交接。
- `cargo test -p war3 --bin game_client dota_local_ready_and_clock_inputs -- --nocapture`：1 passed，0 failed（9.27s）；覆盖菜单/直接 × 槽 1/7，输出见上节。日志还确认 `SCRIPT-CONFIG ok code=1`、`SCRIPT-MAIN ok code=1`、默认与诊断 `GATE-CLOSED reason=no-open-gate (local GameReady record supply pending)`。
- `cargo test -p war3 --test chain_live_e0231 -- --nocapture`：10 passed，0 failed（0.05s）；含缺记录、截断 `ParseError { len: 3 }`、kind=2 不开门、后续帧不重复消费、显式重复 `0x1c` 不二次开门且 `world_start_requests=0`。
- 全量未跑（多窗口令）：未运行全量测试、全量构建、打包、推送；未创建 worktree；未启动 `War3.exe`、未 attach、未做截图/视觉判读。

## 未决项与以取证收口的部分

1. **0x1c 本地生产者与入队**：正式菜单和 `-loadfile` 路径均未找到把 GameReady 送入命令记录的已证写入方；需要独立取证窗口按“独立取证任务 1”的地址/分支取原始证据，闭合时点相对 `config`、世界启动、`main` 及失败/重复完成行为。证据未闭前产品继续停 `WorldInitialized`。
2. **GameTick 本地信用与定时器门读数**：`[DAT_6fbb82bc+0x38]` 的正常时间源/暂停写方不属于 `--timer-clock ts`；现有诊断只验证了显式提供 `now_sec` 时消费者能把两类定时器和回调推进，不证明默认时间来源。
3. **逐调用站 tick handler 注册极性**：E-0231 已证注册站位点，但各调用站（`FUN_6f1c1f20`、`FUN_6f1c2a10`、`FUN_6f284b10/6f284c60`）极性未逐站闭合，产品路径未自动注册；诊断仅显式注册。
4. **本地玩家参与状态 `[player+0x270]` 写方与槽映射**：`GetPlayerSlotState` 默认读 0、`ForceEnumPlayers` 等依赖该字段；本地句柄正确不等于已加入。待按“独立取证任务 3”补齐正式写入方、槽列与首帧时点。
5. **多面板、地图统计、脚本 `PauseGame`、酒馆销售、三维场景、底部控制台**：不在本轮修改范围，仅保留本记录中的依赖与入口，不宣称接通。
