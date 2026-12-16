# 2026-12-17 DOTA-TICK-W 任务记录：DotA 样本走时面消费落码

## 目标

让 `testdata/DotA v6.83d.w3x`（SHA-256 f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c）会话在 `WorldInitialized` 之后真正开启走时，并以 headless 自产入口测试落验收。对应 `docs/DOTA_STATUS.md` §2 行「持续走时、玩家输入、游戏循环」的走时部分，即 §7 建议验证顺序第 1 步「开局与走时」中的「时间推进、计时器回调」。玩家输入、持续呈现、镜头目标与边界、酒馆/选人面不在本刀。

## 对账

- 开工 `git fetch` 后 HEAD＝origin/main＝7c9fd34b。任务书基点 db66ccc9 之后两笔为 RENDER-MTX7-EV、AUDIO-STUB-EV，与本窗面零交集。
- 落库前重 fetch：HEAD＝origin/main＝b1b210ac。班中落库三笔为 RENDER-MTX8-EV（f905d3c0）、BATTLE-QCLS-EV2（8b6daab2）、RENDER-MTX9-EV（b1b210ac），均零 crates 改动，与本窗文件零交集，验证读数有效。共享档 blob 以该基点构造，提交显式带 `--base`。
- `git log --all` 按 dota／走时／DOTA-TICK 检索：任务面零消费。先例 `game_client_dota_entry_e0211` 现文明注「走时门未开」。
- 基准哈希实跑一致：Game.dll e04d1716…0c3a、War3.exe 487622df…e0f2、DotA f7bbaad8…140c。
- 盘面归属不明的改动与 Codex 在途件（`tick_exec/native/presentation.rs`、`tick_exec/state.rs`、`camera_fog/camera.rs`、e0323/e0333 域、tr-battle 等）零触碰零还原。三码文件盘面是 OPENING-CAM-W（ee7b7932）的反向形态，归属不判。
- E-0285 查库＝渲染对象段探针，与走时零命中。

## 证据 ID

- E-0231：事实D（世界时间语义 FUN_6f30ff00）、事实F（CNetSession 状态机与开跑站）、事实G/H（GameTick 下游与命令缓冲信用）、v..ad 轮事实J/K（GameTick 只到定时器管理器域、JASS tick 无独立执行站）、刀13 消费注记。
- E-0211：J3（main 完成码 1）、增补P M②（分发站逐门）与 M⑤（计数字段）、增补Q（TimerStart 双通道注册与 P① 定谳）。

## 资源/REA 依赖

零 REA job，零运行期，零 War3.exe 启动或 attach，零视觉判读。测试输入是安装根 Game.dll 加四 MPQ 与 DotA 样本，带哈希门；语料缺席时默认 skip 并打印原因，设 `WAR3_REQUIRE_DOTA_CORPUS=1` 则缺件必须失败。

## 实现范围

- 新套件 `crates/war3/tests/dota_tick_e0231.rs`，1 个测试。零产品代码改动：走时链（world_entry 接缝②③、tick_runtime、执行域车道）在指定大图上无缺口，没有新增接线。
- 流程：最小装载策略会话→三文件单元编译→config（完成码 1）→`begin_world`→main（完成码 1）→门关基线 3 帧→F3 三站显式注入开门（产品 `--open-gate` 同形）并写入缓冲种子 25→固定步 25ms 推 24 帧。
- 宿主读数与产品组合根同形：信用 10_000、速率档 0；`--timer-clock ts` 供给策略＝定时器域门开、[timer+0x48] 读数取帧时间戳的算术秒。该读数的引擎写方未证（E-0231 未决⑧），是显式输入，不作引擎语义断言。
- 断言分三层。时钟面按证据派生：门关帧零 GameTick 且游戏毫秒不动；门开首帧 delta=75 即 3 回合×3 子步＝9 个 GameTick、游戏毫秒 45；其后每帧 1 回合 3 子步、加 15 毫秒。执行面：每个子步都有一条 `ScriptTick` 摘要，journal 零 `TimerFired` 形状边。回调面只取样本实跑的机械读数：两条计时器登记通路在窗口内均有触发、周期位重臂在案、动作真实执行、`VmError` 与 `EvalBlocked` 均为零、触发器计数逐次加一、活性单位增长。`playability()` 恒假照断，不宣称可玩。

## 读数

三跑逐项相同。

| 项 | 读数 |
| --- | --- |
| 门关基线 3 帧 | gate_open=false，GameTick 0，game_ms 0 |
| 开门 | GAME_STATE_PLAYING，链相位 Playing |
| 窗口 | 26 回合／78 GameTick 子步／game_ms 0→390 |
| 门开首帧 | 9 GameTick，补给步 2 |
| 其后每帧 | 3 GameTick，补给步 1，加 15 毫秒 |
| 地图脚本登记调用站 | TimerStart 34，TriggerRegisterTimerEvent 797 |
| 车道计时器对象 | 49，其中已启动 3 |
| 族1 到期 | 73068（TimerStart 通路 2，TimerEvent 通路 73066），周期重臂 73053 |
| 分发站 | 全部 `Fired`：过门 6506，未过 66558，无条件触发器 2 |
| 动作执行 | 6506 条，结构化失败 0，EvalBlocked 0 |
| 触发器计数 | 观测 34 个句柄的求值计数、7 个的执行计数，断点 0 |
| 活性脚本单位 | 122→592（游戏时间约 0.3 秒起开始创建） |
| 首个走时帧 | 开门后首帧 |

## 自检勘正

首版断言「补给步＝回合数」在门开首帧红（实得 2，期望 3）。原因是缓冲种子 25 覆盖首个回合，不需补给，与事实D 的「不足 25 才补至 ≥0x19」一致。钉值改为「首帧回合数减一、其后每回合一步」，产品无误。

## 未决项

1. 开跑触发源仍是显式注入。记录流 0x1c GameReady 路径已由 `chain_live_e0231` 钉住，本测不重复。
2. [timer+0x48] 值源的引擎写方未证，当前是显式供给。
3. 窗口只有 0.39 秒游戏时间。更长走时、回调行为的逐项核对、首个可操作帧（玩家输入）、持续呈现、镜头/酒馆/选人面均未验证。
4. 回调创建的单位只核了活性计数，身份与正确性未核。
5. 开局 HUD 显隐（DOTA_STATUS §3）未动。

## 验证结果

- `cargo test --workspace --no-fail-fast` 严格模式（`WAR3_REQUIRE_DOTA_CORPUS=1`），15 套件 140 passed／0 failed，EXIT=0：dota_tick_e0231 1（136.84s）、chain_live_e0231 10、entry_cmdqueue_e0231 5、frame_driver_e0231 9、game_client_dota_entry_e0211 1、game_client_script 7、game_session_e0212 9、game_session_live_e0206_e0213 8、game_session_objdata_e0229 5、game_session_pause_play_e0213_e0229 8、tick_runtime_e0231 33、trigger_events_e0211 11、world_entry_e0231 10、world_entry_script_e0231 10、worldclock_e0231 13。
- 环境红一笔：首跑 `chain_live_e0231` 7/10 红，报「临时容器写盘 Os { code: 5 }」，是既有套件写 %TEMP% 根被拒的本机环境问题。把 TMP/TEMP 重定向到项目子目录 `.local/dota-tick-w/tmp` 后复跑全绿。本刀零产品改动，与该红无关。
- 终版二进制另跑两次 `--nocapture`，读数逐项相同（138.66s、149.61s）。
- rustfmt 单文件 `--check` 通过，文件纯 LF。
- `cargo check -p war3 --test dota_tick_e0231`：Finished，EXIT=0，零警告指向本刀文件。
- `cargo check -p war3 --all-targets`：**EXIT=101，基线红，非本刀**。两处都在与 HEAD 逐字节一致的其他套件目标上，按纪律不代修，登记移交：
  - `crates/war3/tests/menu_lan_ingame_e0325.rs:280`（目标 menu_lan_ingame_e0325，E0061）：`start_host` 调用给 7 参，而 `menuflow/lan_net/host.rs:154` 现取 8 参（第 8 个 `bool`）。签名由 716b1e28（12-15，菜单台账 R392 换队槽位重派窗）改动，该测停留在 12-03 旧形。
  - `crates/war3/tests/stopmap/select.rs:302`（目标 melee_stopmap_e0269，E0004）：对 `TriggerJournalOp` 的 match 未覆盖 `FamilyDispatch`、`Family4Patrol`、`Family4PatrolRejected` 三变体。变体由 266cebde（12-11，GAME-TICK-W R226）加入。
- 全量未跑（多窗口令）。

## 账目

- `crates/war3/tests/dota_tick_e0231.rs`（新）。
- `docs/DOTA_STATUS.md`：§2 走时行由「待验证」改「部分接通」，依据行加走时入口测试链接，§8 加核对记录，核对日期改 2026-12-17。
- `docs/evidence/e0231.md`：尾部追加消费注记。
- `docs/evidence/e0211.md`：尾部追加指针注记。
- 本记录。
- EVIDENCE.md 与 TRACKS.md 索引 token、tr-battle 前沿行、对局台账零触碰：前者归收班窗，后两者避让 BATTLE-QCLS-EV 与 Codex 在途件。DotA 面进度载体是 DOTA_STATUS.md。
- 工作件与日志在 `.local/dota-tick-w/`，不入仓。
