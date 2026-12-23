# 自然地图启动链收口 20261223（Booty Bay / Lost Temple headless 停点）

目标：盘点 B8／stopmap／game_client 正式入口中绕过产品自然启动链的显式注入；在既有证据面内让 Booty Bay、Lost Temple 走「地图装载 → 脚本三文件/〈init〉/config/main → 世界启动 → GameStart/GameReady → 时钟泵 → 首次世界更新」产品链，不足处保留注入并登记缺口。纯消费、零 REA job、零 War3.exe 启动/attach、零视觉判读；未取得新 E-ID。

基准身份（任务给定，开工与 docs/evidence 核对）：War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。

## 证据依赖与现有接口复用（未重复实现）

- E-0231：`0x10 CNetEventGameCreate`（parsed + `EVENT_FLAG_PARSED=0x100`）→ `0x1b CNetEventGameStart` 入 `world_start_requests` → `0x1c CNetEventGameReady(kind=1)` 经 `STATE_3→PLAYING` 开走时门；`service_world_start_request` 消费 0x1b 调 `start_world_from_chain`（`begin_world` + 链级 Live）。触发源与两段式（帧前走查记录、帧尾落站/排空）均引用已在档 E-0231，不重证。
- E-0212/E-0213/E-0206/E-0209/E-0239/E-0269/E-0333：地图装载、脚本/世界入口、时钟与 HUD/场景入口既有契约。
- 复用 `WorldEntryChain::{set_chain_join,push_command_record,frame,service_world_start_request,chain_routes,world}`、`ChainJoin`、`ChainRecord::{new,with_event_flags}`、`EVENT_FLAG_PARSED`、`ChainRouteOutcome::{Join,State3,Playing}`，未在 `world_entry` 新增世界启动/时钟/实体/脚本执行实现。

## 本窗改动面

1. `crates/war3/tests/melee_parity_e2e_b8.rs`：`b8_open` 去掉直接 `begin_world` 与 F3 三站 `net_join/net_event_state3/net_event_playing`；改为 `set_chain_join` → 推 `0x10`（parsed）→ `frame` → 推 `0x1b` → `frame` → `service_world_start_request`（检查 `world_initialized`）→ `main` → 推 `0x1c` kind=1 → `frame`；断言三条 `ChainRouteOutcome` 与 `clock_gate_open()`。帧循环 `ts=(f+1)*25` 未改。
2. `crates/war3/tests/stopmap/lane.rs`：与 B8 同序，失败分别返回 `OpenStop::WorldStart`／`OpenStop::Gate`；`crates/war3/tests/melee_stopmap_e0269.rs` 入口锚行改为记录流链；`crates/war3/tests/stopmap/report.rs` 文案改「记录流开跑站链（0x10→0x1b→0x1c）未全过」；`stopmap/select.rs` 同步 B-GATE 表头并补齐既有 `TriggerJournalOp` 新变体：`PlayerStateWritten`/`FamilyDispatch`/`Family4Patrol`/`PurchaseRequested`/`SellUnitEmitted`/`SellUnitFireCore` 列例行（None），`Family4PatrolRejected` 新增 `T-PATROL` 结构化拒（不静默吞掉）。此补臂为恢复 stopmap 编译与停点闭合，不改产品语义。
3. `crates/war3/src/bin/game_client/world_build.rs`：步骤 4 世界启动在 `--open-gate` 下走 `0x10→0x1b→service_world_start_request`，无 `--open-gate` 保留直接 `begin_world` 旧诊断分支；步骤 5 `--open-gate` 推送 `0x1c` 并 `frame` 验证 `session_gate_state()==PLAYING`，否则 `GATE-FAILED station=f3-record-stream` 返回 `EXIT_WORLD`；无 `--open-gate` 仍打印 `GATE-CLOSED reason=no-open-gate (local GameReady record supply pending)`。静音带（4.2–4.5）与相机逻辑未动。
4. `crates/war3/tests/audio_silence_band_e0279_r82.rs`：仅更新源码形状断言——`args.open_gate`/`ChainRecord::new(0x1c` 按末现检查在带外，新增 `ChainRecord::new(0x10` 在入带前断言；音频行为逻辑零改动。

## 每张地图自然链验收矩阵（2026-12-23 本机定向实跑）

| 项 | Booty Bay | Lost Temple | 说明/保留注入 |
|---|---|---|---|
| 自然地图装载（LoadSession） | 是 | 是 | `game_session::LoadSession` 从 MPQ 解出的临时 .w3m 自然装载；开档/解图与安装根档选择仍为 harness |
| 自然 config/main | 是 | 是 | `script_run_named("<init>")`、`script_boot_config()`、`script_run_named("main")` 产品链执行；三文件由测试 `EffectiveStore` 提供 |
| 自然 GameStart | **部分** | **部分** | 0x1b 经 `frame` 走查入队并由产品 `service_world_start_request` 消费执行 `begin_world`+Live；但 0x10/0x1b 由 harness 本地 `push_command_record` 供给，非网络事件源 |
| 自然首个 GameTick | 是（进入 PLAYING 后） | 是（进入 PLAYING 后） | `0x1c` 经记录流/`frame` 达 PLAYING，随后帧循环走 `chain.frame(host,ts)` 时钟泵；`0x1c` 同为本地注入记录 |
| 200 帧稳定 | 是 | 是 | `melee_parity_e2e_b8` 4/4；`stopmap_short_window` 四跑 200 帧通过（game_ms_end=3000，routes=3，events=3，anomalies=0） |
| 显式注入仍存 | 是 | 是 | 见下节清单；自然链未完全闭合 |
| fallback/缺省/错误吞掉 | 无新增 fallback | 无新增 fallback | `world_build` 默认分支仍保留直接 `begin_world` 与写死 `ExecHost`/槽位读数；无错误吞掉，失败分支均返回错误码/停点 |

## 仍保留的显式注入点与缺口

1. **记录源本地供给（B8/stopmap/game_client --open-gate）**：`0x10`、`0x1b`、`0x1c` 以常量载荷由 harness/`world_build` 构造；`ChainJoin{descriptor:[0;DESCRIPTOR_DWORDS],net_a:1,net_b:7}` 为硬编码。缺口：本地网络事件生产/真实事件字段与入队时点证据；下一步需补原版 `0x10/0x1b/0x1c` 记录生产端与描述符来源证据。
2. **`register_tick_handlers()` 产品极性**：B8/stopmap/game_client test 显式调用；原版注册时点/由谁触发未闭（E-0231 缺口），不得删注入。
3. **会话域槽位/版本/控制器注入**：`map_host.slot_states`、`races`、`version`、`players_state[].controller=MAP_CONTROL_COMPUTER` 为固定输入（B8/stopmap/测试）；真实 config/脚本写方未替代。
4. **WorldStartHost/WorldTickHost 固定返回**：`ExecHost`/各 test host 的 `world_init=true`、`timer_gate_38=true` 等为框架输入；仅 `world_build` 接真实产品 driver，但仍有 `args.open_gate` 测试开关。
5. **未纳入本次改动的旧注入**（保留并登记，不越界改）：`crates/war3/src/bin/game_client/local_ready_tests.rs`（直接 `net_join`/`net_event_state3` + 显式 0x1c 记录）；`crates/war3/tests/dota_lane/mod.rs`（`begin_world`+`net_join/net_event_state3/net_event_playing`）；`crates/war3/tests/motion_wire_e0250.rs`（同上）；`crates/war3/src/bin/war3_game.rs`（默认直接 `begin_world`，`--open-gate` 仍三站注入，另有 `--net-stream` 记录流先例未改）。`world_build` 无 `--open-gate` 仍直接 `begin_world` 并报告 `GATE-CLOSED`。
6. **静态未闭**：0x1b service 时 `begin_world` 与链级 Live 的前后序仅由既有接口承载并通过实测，未逐指令证明原版顺序；本地 GameStart/GameReady 事件生产、`WorldStartHost/WorldTickHost` 产品极性、stopmap 前存 `TriggerJournalOp` 分类为本次补编译而定性（含新增 `T-PATROL`），需原版证据复核。

## 失败分支、缺省值与副作用

- B8/stopmap：`frame` 出错直接 panic（B8）或返回 `OpenStop::WorldStart/Gate`（stopmap）；`service_world_start_request` 返回 `None`/`Err`/`world_initialized=false` 均视为引导失败；不进帧循环、不假开局。`0x1c` 后断言状态为 `PLAYING` 且 `clock_gate_open()`，失败即报错。
- `world_build`：`--open-gate` 记录流失败打印 `WORLD-ENTRY-FAILED` 并返回 `EXIT_WORLD`；`JassSession` 失败打印 `JASS-FAILED stage=begin_world` 返回 `EXIT_JASS`；步骤 5 非 PLAYING 打印 `GATE-FAILED station=f3-record-stream` 返回 `EXIT_WORLD`；无 `--open-gate` 保留旧直接 `begin_world` 与 `GATE-CLOSED`（不失败）。副作用：记录流 `frame` 会推世界钟/落站（`chain_routes` 现有 3 条）；`world_build --open-gate` 在 `main` 前已通过 service 初始化 Live。
- stopmap `select.rs`：新变体除 `Family4PatrolRejected→T-PATROL` 外均为例行事件 `None`；若后续需把 `Family4PatrolRejected` 转独立规则/文本，应复核证据后调整。

## 验证结果（本机实测；多窗口令＝全量未跑）

环境：`TEMP=TMP=D:\code\GameCode\war3rs\.local\war3-tmp`；cargo `/d/c-migrated/cargo/bin/cargo`。
- `cargo check -p war3 --bin game_client --test melee_parity_e2e_b8 --test audio_silence_band_e0279_r82 --test chain_live_e0231`：通过（仅既有 warning）。
- `cargo test -p war3 --test melee_parity_e2e_b8`：4/4（含 Booty Bay/LT 200 帧）。
- `cargo test -p war3 --test world_entry_e0231`：10/10；`worldstart_e0231`：10/10；`worldclock_e0231`：13/13；`frame_driver_e0231`：9/9；`evidence_index_format`：6/6。
- `cargo test -p war3 --test audio_silence_band_e0279_r82`：9/9；`chain_live_e0231`：10/10；`game_client_entry`：8/8；`game_client_script`：7/7；`world_entry_frame_host_gate_e0313`：13/13；`world_entry_fxhost_e0231_e0313`：27/27。
- `cargo test -p war3 --test melee_stopmap_e0269`: `stopmap_entry_matches_b8_formal_entry` 1/1（入口锚 37 行对上 B8）；`stopmap_short_window` 1/1（booty/lt × base/comp 四跑 200 帧，verified 全过；停点 K-GATE=3 基线，comp 另 D-NOTE=16；anomalies=0）。
- `cargo test -p war3 --bin game_client world_build::tests::dota_local_ready_and_clock_inputs`：1/1；`cargo test -p war3 --bin game_client top_hud_tests::top_hud_dota_play`：1/1（此前验证记录，GATE-OPENED state=GAME_STATE_PLAYING）。
- 前存失败（非本窗文件/改动，未修）：`cargo test -p war3 --test world_entry_script_e0231`：8/10，2 失败——`script_selection_reaches_hud_from_the_correct_store_and_player`（EntityId 2147483648 vs 0）、`bin_script_lane_double_run`（实际 `lane=installed words=46870`，测试期望 45222）；失败来自既有 `war3_game`/产品代码面，非本窗触及文件。
- **全量未跑（多窗口令 2026-12-05）**：未运行 `./war3rs.ps1 test`/`build`、`cargo test --workspace`。

## 未决项 / 下一步取证需求

1. 本地 `0x10/0x1b/0x1c` 事件生产端、真实 descriptor/net 参数与入队时点；2. `register_tick_handlers` 产品注册极性；3. `WorldStartHost/WorldTickHost` 在正式客户端中的真实读值来源（替换固定 host）；4. 槽位/版本/控制器由正式 config/main 写方产生而非注入；5. stopmap 新 TriggerJournalOp 语义分类（尤其 `Family4PatrolRejected→T-PATROL`）复核；6. `world_entry_script_e0231` 两前存失败的归属窗口处理。

未改 `docs/EVIDENCE.md` 索引与其它窗口文件；未提交前需按 `window_stage.py sentinel --fix` 流程只提交本窗文件。
