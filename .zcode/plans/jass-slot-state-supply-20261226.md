# 核对并接入 JASS 槽状态的装载供给（写码窗，2026-12-26）

## 目标

- 复核 E-0342 `FUN_6f282510`（槽状态装填）原始字节读位与既有 9B 槽记录字段，校对玩家关联查询与观察者覆盖顺序，修正 `docs/evidence/e0342.md` 的产品接线注记。
- 以 `SlotRecord9B::decode/encode/is_observer_slot`、`MapHostState`、现有 native 与 `install_script_lane` 为复用入口，落地槽记录带 → 产品读域投影；只接有证据的供给来源与阶段，不用本地玩家句柄、地图玩家数或会话 PLAYING 模拟槽状态。
- 覆盖 Open/Closed/已占用/人/AI/未匹配人/观察者、无效句柄、`GetPlayerController` 独立读写、资源数值表零溢写，以及 `PLAYING→LEFT` 离场写站与触发时点。

## 开工基线与纪律

- 工作区 `D:/code/GameCode/war3rs`；HEAD `64e405d75`；`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`。
- 原版哈希核对：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（与 `docs/EVIDENCE.md` 一致）。
- 本窗未启动原版程序、未投新 REA job、未用运行期探针、无视觉/OCR/截图判读；仅静态字节复核与 headless 测试。
- 盘面已有他窗在途改动（`tick_runtime.rs`/`host.rs`/`world_entry` 文档与 `phase.rs`/`frame_driver_e0231.rs`/`tick_runtime_e0231.rs` 等）原样保留、未纳入本窗提交；`world_entry.rs` 与 `world_entry/script.rs` 含他窗文档段，提交仅分离本窗增量。

## 证据 ID 与资源/REA 依赖

- 证据：E-0342 事实4、增补 D5/E3（`docs/evidence/e0342.md`），并新增增补 G（本窗字节复核与产品注记）；E-0245（InitBlizzard 玩家 native/资源表）；E-0321②（`SlotRecord9B` 9B 字段序/观战哨兵）；E-0327（玩家扩展域 `handicap`/`on_score_screen`/种族偏好）；E-0266（`RemovePlayer` 写站）。
- 资源/REA 依赖：无新 REA job、无新资源解析；对库内 `FUN_6f282510` 原始字节（Game.dll，`0x6f282510..0x6f282957`）作 capstone 静态全量复核并与既有证据对读。

## 原版字节复核结论（`FUN_6f282510`）

- 头部：收集槽序写 `CGameWar3+0x2bc`；gate `active_count==byte[block+0x11] && total_count==dword[block+4]`，任一不等返 0 零写；门后预清 `[+0x268]==5 && [+0x278]!=-1` 旧桶；`block+0x10` 位图控制地图信息 `+0x38` 位（产品未建模）。
- 逐记录：9B 记录 = `{+0 玩家id,+1 下载进度,+2 槽状态,+3 控制器,+4 队伍,+5 颜色,+6 种族位码,+7 AI 难度,+8 残障百分比}`；`matched=FUN_6f30e020(rec[0],0)`（无会话表/查无 → `0xff`）。
  - EMPTY = `rec[2]!=2 || (rec[3]==0 && matched==0xff)`：写 `+0x270=0`、清名；不写 controller/color/race_flags/AI 难度/handicap；仍执行摘旧桶（`+0x278→-1`）。
  - 非空：`+0x268=rec[3]`、`FUN_6f24d8a0`、`+0x26c=rec[7]`（**AI 难度**）、`+0x270=1`、`+0x264=rec[5]`、`+0x25c=((old^rec[6])&0x40)^rec[6]`、`handicap=rec[8]*0.01f` 钳 `[0x6fb5939c,0x6fbb8248]`（后址静态初值 0.0f，运行期/既有 E-0327 语义 100.0f，保留注记）；随后按 `rec[3]` 写名（人查姓名表；AI 按 AI 难度选 `COMPUTER*` 串）。
  - 所有记录先摘旧桶；非空记录 `rec[4]==0x0c` 入观察者栈（不归桶），否则按 `rec[4]` 归桶（产品 `team=Some(rec[4])`）。
- 观察者尾段（栈逆序）：`+0xf0=1`、条件 `[param_1+0x34]&0x400000` → `+0x2a8=1`、`+0x270=2`（覆盖先前 PLAYING=1）、`+0x31c=0`。
- 未建模：名字/`+0x24` 串、`+0x2a8`、`FUN_6f24d8a0` 聚合、`CGameWar3+0x2bc` 数组副本、`CGameWar3+0x28` 本地槽 word 与 `FUN_6f30f7a0/f8a0/f760` 回调、`block+0x10` 地图旗位、分桶链表本体（产品以 `players_state.team` 承载）。

## 查过/复用的公共接口

- `crates/war3/src/glue/teamsetup.rs`：`SlotRecord9B::{decode,encode,is_observer_slot}`、`TEAM_OBSERVER_SENTINEL`。
- `crates/war3/src/script_runtime/tick_exec/native/players.rs` 与 `player_trig_geom_natives/player.rs`：实际读域核对（`MapHostState.slot_states/players_state`、`ai_difficulties`、`player_observers`、`PlayerExtStore.handicap/on_score_screen`）；`TickExecCore.player_states` 确认是 `GetPlayerState/SetPlayerState` 资源数值表（金木），非槽状态表。
- `crates/war3/src/world_entry.rs` / `world_entry/script.rs`：`WorldEntryChain` 现有 `*_supply` 字段模式（`ai_script_source`、`unit_init_table`、`unit_stock_defaults`、`hero_setup_table`）与 `install_script_lane` 重装/绑定序；本次新增 `slot_record_band_supply` 同形接入。
- `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`、`tests/player_result_e0266.rs`、`tests/world_entry_script_e0231.rs`：沿用编译/装配/`try_call`/`mk_chain` 既有模式；查过 `tests/common/`，无新增通用辅助件需求（原版向量来自 `SlotRecord9B` 9B 字段与 `FUN_6f282510` 锚）。
- `docs/EVIDENCE.md`、`docs/evidence/e0342.md`、`evidence/summaries/ev-p2-initbase-closure.txt`：证据只读核对。

## 实现范围（本窗文件）

- 新增 `crates/war3/src/script_runtime/tick_exec/slot_record_band.rs`：`SlotRecordBand`、`SlotRecordBandBranch`、`SlotRecordBandEntry`、`SlotRecordBandApply`、常量与 `TickExecCore::apply_slot_record_band`（含完整原版锚点/产品边界注记；头部预清、gate 拒零写、逐记录分支、观察者栈逆序尾覆盖）。
- `crates/war3/src/script_runtime/tick_exec.rs`：挂 `mod slot_record_band` 并 re-export 公共类型/常量。
- `crates/war3/src/world_entry.rs`：`WorldEntryChain` 新增 `slot_record_band_supply` 字段与 `install_slot_record_band`/`slot_record_band`（车道在场即刻投影，未在场存链级）。
- `crates/war3/src/world_entry/script.rs`：构造器初始化字段；`install_script_lane` 重装/装入时自动重放槽记录带。
- 新增 `crates/war3/tests/jass_slot_state_e0342.rs`（6 用例）：9B 原版向量；全分支投影（Open/Closed/人/AI/未匹配人/观察者）；无效句柄；`GetPlayerController` 独立读写/后写覆盖/`session_controllers` 优先序；资源表零溢写；gate 拒零写；观察者逆序覆盖；`RemovePlayer` `PLAYING→LEFT` 写站与 fire/动作时点。
- `crates/war3/tests/world_entry_script_e0231.rs`：新增 `slot_record_band_supply_replays_with_script_lane`（Booty Bay 真档会话上验证未供给缺省 EMPTY、先供给后装车道、重装重放、车道在场即刻投影）。
- `docs/evidence/e0342.md`：修正字节标签/写位与产品接线注记（`player_states` → `slot_states` 等实际读域；`+0x26c`=AI 难度、race 位码写 `+0x25c`；观察者先 1 后 2 覆盖序；EMPTY 摘桶；gate/预清；新增增补 G 记录实现、来源对账、未建模与验证）。

## 未决项与交接

- **真实本地入口上游未接**：`PlayHandoff{request,adv_flags,multiplayer}`、`PlayRequest{map_path,flags,game_type_flags}`、`GameSession` 均无 9B 槽记录带/槽序数组/玩家关联查表；`MapLobbyMeta.initial_slots`（`.w3i`）仅 `menuflow/lan/chatroom.rs` LAN TeamSetup 消费，未接 `GameSession`/`LoadSession`/`WorldEntryChain`。因此菜单 Play 与直接地图入口当前仍无已证槽记录来源，`GetPlayerSlotState` 保持缺省 EMPTY(0)、`GetPlayerController` 缺省 5；未用 `script_local_player_slot`/地图玩家数/会话 GameStatus 代填。
- **正式接线归属**：`crates/war3/src/bin/game_client/world_build.rs` 未改（归本地 GameReady 窗先落盘后移交）；`PlayHandoff`/大厅文件归属未越界（LAN 回归测试文件未触碰）。交接条件：待有证据上游（NGS/CTeamSetup 9B 记录带 + 槽序数组 + 玩家关联查表）接入后，经 `WorldEntryChain::install_slot_record_band` 供给（或直接调用 `apply_slot_record_band`），再由 GameReady 窗复核 Booty Bay/Lost Temple 装载与 `config/main` 读站。
- **未建模项**：见增补 G（名字/`+0x24`、`+0x2a8`、`FUN_6f24d8a0`、`+0x2bc` 数组、`CGameWar3+0x28` 及会话回调、`block+0x10` 地图旗位、分桶链表本体）；`0x6fbb8248` 静态 0.0f 与运行期/产品 100.0f 差异保留取证注记。
- **既有失败（非本窗引入，未代修）**：`jass_tick_exec_e0211_e0231::unit_faces_and_unit_event_registration` 断言 `UnitRecord.flags_20==0` 失败（实得 2，创建期置可选旗，源自既有创建链行为与旧断言不一致；本窗未改 `state.rs`/单位创建）。

## 验证结果（定向；全量未跑〔多窗口令〕）

- `CARGO_PROFILE_TEST_DEBUG=0 cargo check -p war3 --lib`：`Finished dev profile ... in 9.27s`，EXIT=0。
- `CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test jass_slot_state_e0342`：`6 passed; 0 failed; 0 ignored`（slot_record_9b_original_field_vector、slot_record_band_projects_all_branches_into_existing_player_reads、slot_record_band_controller_independent_read_write、slot_record_band_gate_rejection_writes_nothing、slot_record_band_observer_tail_overrides_in_reverse_stack_order、slot_record_band_remove_player_writes_left_after_fires）。
- `CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test world_entry_script_e0231`：`11 passed; 0 failed; 0 ignored`（含新增 slot_record_band_supply_replays_with_script_lane）。
- `CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test battle_player_trig_geom_e0327`：`7 passed; 0 failed; 0 ignored`。
- `CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test jass_tick_exec_e0211_e0231`：`39 passed; 1 failed`；唯一失败 `unit_faces_and_unit_event_registration` 为既有断言/行为偏差（见未决项），过滤该用例复跑 `39 passed; 0 failed; 1 filtered out`。
- `game_client` 正式接线未改，故未加该 bin 定向 check 与 `dota_local_ready`（测试构建中 bin 正常编译，仅既有 dead_code 警告）。
- L1 记账（按 `docs/ACCEPTANCE.md`）：原版 9B 字段向量 + `FUN_6f282510` 字节锚投影用例 L1 定向套件绿（6/6），链级供给/真档 Booty Bay L1 定向绿（11/11）；因真实本地入口槽记录上游未接且多窗期未跑全量门，功能面级验收不宣称通过、保持未裁决，待供给交接后复核。

## 提交与留痕

- 本窗提交仅含：`crates/war3/src/script_runtime/tick_exec/slot_record_band.rs`、`crates/war3/src/script_runtime/tick_exec.rs`、`crates/war3/tests/jass_slot_state_e0342.rs`、`crates/war3/tests/world_entry_script_e0231.rs`、`docs/evidence/e0342.md`、本任务记录。
- 并行窗口在 2026-12-26 提交 `078647b8f`（`world_entry/tick_runtime: consume E-0342 three-key subscription contract`）时，按路径整文件带入了本窗在 `crates/war3/src/world_entry.rs`（`slot_record_band_supply` 字段与 `install_slot_record_band`/`slot_record_band`）与 `crates/war3/src/world_entry/script.rs`（构造器初始化与 `install_script_lane` 重放）的增量；复核 `git show 078647b8f` 与当前 HEAD 均包含该增量，故本窗提交不再重复包含这两件；本窗其余文件与 `slot_record_band.rs` 模块本体由本窗提交落库。其他窗口改动（`tick_runtime`/`world_entry` 文档段、`docs/EVIDENCE.md`、`docs/tracks/tr-battle.md`、battle 台账、E-0343 探测文件）未纳入本窗提交、原样保留。
