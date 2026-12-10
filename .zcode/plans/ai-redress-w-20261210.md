# AI-REDRESS-W AI 域先存红裁决窗任务记录（2026-12-10，对局台账 R224）

## 目标

WSIM-W（R222，`8610e139`）移交两笔债务的裁决与登记：①`battle_ai_drive_e0330` 19/21 先存红两枚（AI Sleep 分段唤醒时序）根源归属裁定；②`crates/war3/src/world_runtime/ai/{drive.rs,mod.rs,nullctx.rs}` 三件工作树 M 归属裁决。裁决＋登记为主，修复须证据支撑；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates/ 触碰（三件 M 裁决对象非修改对象）。

## 开工基线

- 开工 HEAD=`cc6680ca`（MENU-EV14 R175 已落库）；哨兵 `SENTINEL: clean`。
- 基线哈希 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`。
- 必读文档：AGENTS.md／docs/PROJECT.md／docs/EVIDENCE.md（索引）／docs/TRACKS.md／docs/tracks/tr-battle.md／docs/CONVENTIONS.md／docs/COLLABORATION.md。
- 号位：实读 `battle-parity-ledger.md` 末节=R223（CAM-EV）→ 顺延认领 **R224**。
- 查库命中即引：E-0330（AI1-EV R71 取证＋增补二/三消费档）、E-0231（TIMER-EV2/TIMER-EV3/TIMER-EV4 消费注记与收割核机形）、E-0292（DestroyTimer 族，域邻接）；零新投 job。

## 裁决链（每步依据）

### 第一步：三件 M 归属裁决

| 文件 | diff 形态 | 判定 |
|---|---|---|
| `nullctx.rs` | `matches!` 折行 1 hunk（37-44 行区） | 纯格式 |
| `mod.rs` | `pub use` 字母序重排 2 hunk（nullctx/timer 两行移位） | 纯格式 |
| `drive.rs` | 长链合并／签名折行／方法链缩进／双空行 4 hunk（565/685/797 行区） | 纯格式 |

依据链：
1. `git diff` 逐 hunk 通读：合计 18+/27−，零 token 语义改动（无标识符/字面量/控制流变化）。
2. 方向验证：工作树版 `rustfmt --edition 2021 --check` 三件 **EXIT=0**（幂等＝canonical）；HEAD 版同命令（`git show HEAD:` 落 `.local/ai-redress-w/headcheck/`）**EXIT=1**（非幂等）——M=2021 归一方向整批格式化（按记忆配方「2021 归一→宜提交」）。
3. 引入面：三件 mtime 同秒 **2026-12-10 20:22:05**；ai 域其余四件（timer/player/tactical/economy）HEAD 版 rustfmt --check EXIT=0（已 canonical）＝20:22 一批 ai/ 域 scoped 归一扫、三件唯一残面。
4. 引入窗排查：WSIM-W 20:26:25 提交（8610e139）零卷入且提交信息明记「班中他窗在途 ai/drive.rs 系格式级改动同域在途」；FONT-W2（ed186d8e）/SPLAT-STRIP-W3（144e4bae）/MENU-EV14（cc6680ca）提交信息均明记 ai 系零触碰——**引入窗不明**。
5. 处置：登记**可收编**（非两红根源，见第二步；非任何套件红因）；本窗零触碰零提交，归任一后续触及 ai 域的窗口顺手收编或格式整扫窗统一处理。

### 第二步：两红复现与定位

复现（`.local/run_test_temp.sh` 隔离通道，TEMP 子目录；首跑 BUILD-FAIL=共享 target 竞态瞬态〔FONT-W2 先例〕，直接 `cargo test --no-run` EXIT=0 后复跑通过）：

```
test result: FAILED. 19 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
EXIT=101
```

- 红1 `long_sleep_splits_into_chunks_then_remainder`（tests/battle_ai_drive_e0330.rs:718）：`assert_eq!(plan.remaining_chunks, 0)` **left=1 right=0**。250.5s 三段链：首段挂单（segment=120/chunks=2/余量位型）与第 1 段 tick(120) 到期（runs=1/chunks 2→1/segment=120）全过；第 2 段 tick(240) 到期后计划未推进。
- 红2 `integer_multiple_sleep_takes_micro_segment_before_wake`（:774）：`assert_eq!(t.runs, 2)`（「微段到期才唤醒」）**left=1 right=2**。120.0s 整倍数链：首段与整段到期（chunks→0/segment=1e-4 位型 TIMER_MIN_SECONDS_BITS）全过；微段到期 tick(120.0001) 未唤醒。

定位：两红同签名＝**handler 窗重排（rearm）节点在下一 tick 永不到期**。单段 Sleep（无重排）全绿；真档单段链 corpus 4/4 绿；同域四套件 80/0 全绿（见「验证结果」）——红面恰隔离在「handler 窗重排→第二次到期」一条缝上。

### 第三步：根源裁决（AI 域窗 or TIMER 域窗 or 无主 M）

机制推演（tick_consumers/mod.rs `step_family_with_dt` 现行形＋tick_exec/runtime.rs handler 窗现行形，全部 git 在档）：

1. 推进支（`src_048<=cand`）：`now_040←src_048`→收割①（threshold=src_048）→重基（剩余堆节点 due−=src_048）→`now_040←carry`（≈0）→收割②（threshold=carry）。族钟在推进支后切入**新纪元相对域**。
2. AI 线程定时器 fire 的 handler（`on_thread_timer_expiry`→`ThreadTimers::on_expire` 重排 `push`→`timer_domain.insert`）在 step_family **返回后**执行（runtime.rs:210-216 注记在档＝TIMER-W3 落定的「收集先于执行」建模分歧，引擎同收割可重弹面沿留）；重排 due=`soft_add(f.due, seg)`＝**绝对域**值（f.due=被弹节点绝对 due；per-fire 等位 `now_040=f.due` 窗后恢复 tail=carry）。
3. tick(240)：dt=120→cand=soft_add(0,120)=120；`src_048(240)<=cand(120)` 不成立→空转支 threshold=cand=120<240→不收割。与红1 断言值（chunks 停 1）逐位合。微段链：tick(120.0001) 时 cand=0.0001<120.0001 不收割→runs 停 1，与红2 断言值逐位合。
4. 机械预测（本窗裁决记录，未改码验证）：两链末段将分别在约 tick(360)／tick(240.0002) 迟到唤醒（族钟落后 src 恒=推进支 src_048 量）。

引入提交（git 静态锚逐笔核）：

| 提交 | 收割核形态 | 与 AI 套件兼容性 |
|---|---|---|
| `b0b7037d`/`094dd23c`（12-04，套件落库） | 族钟恒=值源绝对域＋单趟收割（`fam.now_040 = now`） | 全绿（档面三认领节验收在案） |
| `9f8372b0`（12-07 TIMER-ELAPSED-W） | 同上旧形（step_family:430 `fam.now_040 = now`） | 兼容 |
| `e094d30d`（12-07 TIMER-W2） | 推进支/carry 尾写机已落，但**空转支 threshold=值源**（「两支同=值源」沿守；「弹出成员归属未证=沿留」在档） | 兼容——重排节点绝对 due 仍被 tick(240) 值源阈值收割 |
| **`3668cb06`（12-08 TIMER-W3/R169）** | **空转支弹出基勘正为 cand**（TIMER-EV2 ② 引擎真值）＋handler 窗 per-fire 等位＋窗后 tail 恢复 | **不兼容——引入红**（重排绝对域 due×族钟相对域 threshold 首次相撞） |
| `e11bd46c`/`c6cd8dfa`（12-08 TIMER-W4/W5） | rebase_family 落地＝in-step 节点纪元平移闭合 | 红维持（handler 窗插入不受重基） |
| `8610e139`（12-10 WSIM-W/R222） | ai/timer.rs 纯注释回写（提交自证零非注释删行） | 零行为面 |

**裁决：两红归属 TIMER 域窗**——TIMER-W3 引入、W4/W5 维持的「收割核纪元机×handler 窗后置」交接缝。排除项：
- 非 AI 域缺陷：AI handler 的重排 due=`soft_add(旧due, seg)` 恰为引擎形（TIMER-W2 ③/TIMER-EV2 ② emu 钉「重臂 due=soft_add(旧 due,node+8)」、emu E6 19.5 位级），AI 侧零可修点。
- 非无主 M 引入：三件 M 纯格式级（第一步），零语义。
- 非 WSIM-W 行为面：ai/timer.rs 纯注释；其 tick_consumers/anchors 改动面（C1 族映射重排等）为本窗套件 80/0 全绿下的既有收口面。
- 引擎真值下该缝不存在：引擎 handler 同收割内执行→重排入堆在重基前→被重基平移→收割②/下一 tick 相对域恰期收割（「同收割可重弹」emu 形）。

### 第四步：窄修裁定＝登记移交不修

- 任务④前置条件核：根源可由既有证据定案 ✓；非他窗在途语义件引入 ✓（M 纯格式级）——前置成立。
- 但**证据正确形无唯一窄修落点**：
  - 候选形 A（handler 移回收割内执行＝引擎形）：翻 TIMER-W3「收集先于执行」登记分歧；jass_tick_exec_e0211_e0231（30）/tick_runtime_e0231（33）/save_restore_p2（8）/trigger_journal（5）等 TIMER 域 pinned 套件面全线重验——跨域 pinned 机器改动，非窄修。
  - 候选形 B（handler 窗插入纪元平移补偿）：须区分收割①/② 来源与 src_048——wrap 场景（300s 纪元回绕）offset=f.due−carry≠src_048（仅等值情形一致）＝需 per-fire 元数据或产品自建纪元基观测面（`last_refresh_048` 产品自建先例可援）；同样落在 TIMER 域 pinned 机器。
- 两形都非 AI 域文件域内可闭的窄修，且 TIMER 域现役 pinned 套件不在本窗验证面——**登记移交不修**。移交对象＝TIMER 域窗（或 WSIM-W 已登记的世界模拟整合窗面「族2/3 派发与族4 fire 执行域接线」一并消化）。修复验收＝两红转绿＋TIMER 域 pinned 套件定向全绿；沿留登记＝wrap 场景 handler 窗重排引擎真值形（EMU EM2 对拍）。

## 实现范围

纯裁决登记窗：零 crates/ 触碰、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。登记面三件：
1. `docs/evidence/e0330.md` 追加「先存红裁决（AI-REDRESS-W，2026-12-10…R224）」节（①复现定位②根源裁决链③M 归属④窄修裁定；纯 LF 追加）。
2. `.zcode/plans/battle-parity-ledger.md` 追加 R224 节（纯 LF 追加）。
3. 本任务记录（纯 LF 新件）。

ai 三件 M 工作树零触碰（含零暂存）；EVIDENCE.md/TRACKS.md/tr-battle.md 不在本窗文件域（索引 token 与前沿行归收班窗，R168/R174/R175 先例）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

| 套件 | 读数 | EXIT |
|---|---|---|
| `battle_ai_drive_e0330`（复现主对象） | 19 passed; 2 failed（红1 :718／红2 :774，断言值 1≠0／1≠2） | 101 |
| `battle_ai_e0330`（同域隔离性） | 56 passed; 0 failed | 0 |
| `battle_ai_drive_corpus_e0330`（真档单段链） | 4 passed; 0 failed | 0 |
| `battle_fmod_e0330`（同域） | 9 passed; 0 failed | 0 |
| `game_client_ai_g12_e0330`（同域） | 11 passed; 0 failed | 0 |
| `cargo check -p war3 --lib` | Finished（30 warning 全数 HEAD 既有面，零新增） | 0 |

- 全部套件读数为 `.local/run_test_temp.sh` 隔离通道实际输出（日志存 `.local/ai-redress-w/suite_*.log`）。
- 触及件=纯文档三件（e0330.md／台账／任务记录），零 rustfmt 面；行尾守恒=e0330.md 纯 LF、台账纯 LF（3962→追加）、任务记录纯 LF，均字节级核过。
- 基准哈希动前 certutil 实跑一致（见开工基线）；哨兵 clean；号位=R224（台账末节 R223 实读顺延）。
- 首跑 BUILD-FAIL 一次（共享 target 竞态瞬态，FONT-W2 先例）如实记录；复跑稳定。

## 未决项与移交

1. 两红修复＝TIMER 域窗（候选形 A/B 见第四步；验收=两红转绿＋TIMER 域 pinned 套件定向全绿）。
2. wrap 场景（300s 纪元回绕）handler 窗重排引擎真值形＝EMU EM2 对拍（沿留登记，归 TIMER 域取证/消费窗）。
3. ai 三件 M 收编＝任一后续触及 ai 域的窗口顺手收编（纯格式级、rustfmt 幂等、宜提交向）或格式整扫窗统一处理；本窗零触碰。
4. 本窗未改任何行为码——两红维持 19/21 先存红状态移交（非本窗新增红，裁决记录在 e0330.md）。
