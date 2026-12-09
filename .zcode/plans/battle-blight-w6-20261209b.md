# BLIGHT-W6 重复派工识别窗（2026-12-09；同任务书第三次重发，命中即停零消费）

## 目标与识别

任务书＝消费 `docs/evidence/e0278.md`「增补（BLIGHT-EV6，R194，`bffc3558`）」落码契约
**C-B30..C-B35** 六件全量（纯消费写码窗）。开工按纪律第一步查库（项目记忆
`INDEX-battle.md` 首条）＋台账 HEAD 末节 grep，**命中即停**：

- 对局台账 `R197` 节（2026-12-08）＝BLIGHT-W6 对局线纯消费写码窗，消费的正是
  E-0278 增补 BLIGHT-EV6 契约 C-B30..C-B35 六件全量；提交 `8b7d1fd4`
  （2026-12-08 21:44，`feat(battle): BLIGHT-W6 纯消费写码（对局台账 R197）…`）
  已在 main 与 origin/main。
- 落码面在树复核：`crates/war3/src/world_runtime/player_trig_geom/blight_core/ev6_contracts.rs`
  （1253 行，event_walk_6f0f2e50／event_dispatch_6f0f2f00／kind1_recycle_6f02f0e0／
  angle_to_world_6f7203e0／lend_event_triple_6f0f3470＋ANGLE_WORLD_CONST_VALUE=-98304.0f＋
  IPSE_PROXY_CLASSES 16 项＋Ablr/Acrg/Babr RTTI＋UNIT_FLAG_IS_IN_CARGO）＋
  `blight_core.rs` 挂接＋首窗任务记录 `.zcode/plans/battle-blight-w6-20261208.md`（67 行）。
- **重复派工定谳**：同任务书第三次重发（首窗 12-08 收班；12-09 已重发两次均命中即停，
  实录见项目记忆 `war3rs-blight-w6-r197-20261208.md`）。派工侧重复源头未消。
- 任务书前提「此前同任务窗曾开工未提交即中断」与事实不符：该窗已完成并提交（`8b7d1fd4`）
  推送 origin/main，非中断半成品；本窗 `git status` 复核工作树**零本任务残留**。

## 证据锚（查库命中即引，零重复取证、零 REA job）

- 主证：`E-0278`（`docs/evidence/e0278.md` 增补 BLIGHT-EV6，R194，`bffc3558`）＋
  三份摘要 `evidence/summaries/blight-ev6-{static,slk,emu}.txt`（首窗已消费钉锁）。
- 台账：`.zcode/plans/battle-parity-ledger.md` HEAD（`e629b4fd`）R197 节（grep 实证）。
- 既有套件：`battle_blight_core_e0278`（首窗 45 测含 `w6_*` 新 7）沿守，本窗零改动。

## 目标二进制与工作树核对

- `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ／
  `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （`testdata/WarcraftIIIFrozenThrone/`，实测与 `docs/EVIDENCE.md` 基准一致）。
- 工作树改动全为他窗在途面，本窗零触碰：
  - `M .zcode/plans/battle-parity-ledger.md`＝他窗陈旧基 0 增纯删盘面（删已入库 R201/R202 节，
    用户 2026-12-09 裁决保持不动留给归属窗）；`M docs/EVIDENCE.md`／`docs/TRACKS.md`／
    `docs/evidence/e0313.md`／`e0317.md`／`e0334.md`＋7 个 untracked（menu-ev11／fhdrv-ev4 件）
    ＝MENU-EV11／FHDRV-EV4／E-0337-W 等在途窗文件面。

## 验证结果（当前 `HEAD=e629b4fd` 聚焦复验，主目录共享 target 定向实跑）

- 任务书验收清单五套件（`cargo test --workspace --test <套件>` 一次调用，重定向
  `.local/blight-w6-20261209b/test-five-suites.log`）：**EXIT=0，117 passed / 0 failed**
  - `battle_blight_core_e0278`：**45 passed / 0 failed**（与 R197 收班读数一致）
  - `battle_player_trig_geom_e0327`：7 passed / 0 failed
  - `jass_tick_exec_e0211_e0231`：40 passed / 0 failed
  - `melee_e0278`：**10 passed / 0 failed**（与 R197 收班读数一致）
  - `native_coverage_audit_e0211`：15 passed / 0 failed
  - （Compiling=1，零整库重编）
- `cargo check -p war3`：EXIT=0（26 warning 全为 lib 既有基线项，0.21s 空转零新触发）。
- 日志目录：`.local/blight-w6-20261209b/`。
- **全量未跑（多窗口令 2026-12-05）**。

## 边界（命中即停）

零码面、零 crates/ 触碰、零共享文档（EVIDENCE/TRACKS/台账/e0278.md）触碰、
零 REA job、零新 E-ID、未认领 R 号（先落保号纪律）、零 War3.exe 启动/attach、
零运行期探针、零视觉推断；收尾按 HUD-W11 先例收尾公式＝本任务记录单件提交＋push。

## 账目与后续

- 本窗唯一提交：本任务记录（单件）；验证日志不入 git（`.local/`）。
- 若用户意图是对 C-B30..C-B35 之外补新消费（如 BLIGHT-EV6 之后的新取证沿留），须明示另立新刀；
  当前 E-0278 增补 BLIGHT-EV6 六契约已全量落码收班，无未消费余面。
- 派工侧重复源头（同任务书第四次派发）实录已并入项目记忆
  `war3rs-blight-w6-r197-20261208.md`（「已发生两次」→ 三次重发）。
