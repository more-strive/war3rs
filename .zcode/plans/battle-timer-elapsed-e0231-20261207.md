# TIMER-ELAPSED-W 写码窗任务记录（2026-12-07，E-0231）

## 目标

把 `TimerGetElapsed`（0x6f1f8f50→FUN_6f2148d0）从结构化拒绝改为按 E-0231
增补（JGAP-EV）Q3 定谳的真读数：正常 JASS/native 入口解析句柄→运行态
`remaining = soft_sub(due, now)`→`elapsed = soft_sub(timeout, remaining)`；
暂停/未启动态用产品 `TimerExtRecord` 显式剩余（`+0x50`）做同式外层软减；
解析失败返 0.0。只消费已登记证据，零 REA job、零 War3.exe 启动/attach、
零运行期探针、零视觉/截图推断。

## 开工核对

- HEAD `b1d8d5de`；`python -I scripts/window_stage.py sentinel --fix`＝clean
  （index == HEAD tree）。
- War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  ／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  certutil 实跑与档头一致（`testdata/WarcraftIIIFrozenThrone/`）。
- 查库先行（命中即引，零重复取证）：`docs/evidence/e0231.md`「增补（JGAP-EV
  2026-12-06）」Q3＋`evidence/summaries/jgap-ev-static.txt` §Q3（FUN_6f2148d0
  全体/入口/CAgentTimer vt/三 getter 体）＋`evidence/summaries/jgap-ev-emu.txt`
  E1/E2（位级对拍）＋`.zcode/plans/battle-jgap-ev-20261206.md` Q3 摘要。
- 证据锚：FUN_6f2148d0（elapsed 核）、0x6f1f8f50（TimerGetElapsed 入口）、
  0x6f043460（vt+0x1c elapsed getter）、0x6f0438c0（vt+0x18 remaining getter）、
  0x6f0433c0（vt+0x10 timeout getter）、0x6f0528b0（软浮点减）。

## 证据契约（逐句定谳面）

1. **入口解析门**：TimerGetElapsed 0x6f1f8f50 `FUN_6f1d0dd0(handle)` 返回空→
   EAX=0（0.0f 位型）；产品面＝句柄不在 `TickExecCore.timers`（CreateTimer
   产物表）→ 返回 REAL 0.0。
2. **状态分支**（FUN_6f2148d0 门 `[this+0x30]` 节点非空 且 `[node+0x12]`
   bit0==0）：产品面＝`TimerExtRecord.running`（TimerStart 置真／PauseTimer
   置假，与 TimerGetRemaining 同源）。
3. **运行支**：`remaining = due − now`（0x6f0438c0：`[node+4] −
   [*(node+0xc)+0x40]`，软浮点减 0x6f0528b0）；`elapsed = timeout − remaining`
   （0x6f043460：vt+0x10 − vt+0x18，同软减）。产品＝两段 `soft_sub`，**两次
   f32 运算逐段舍入、负结果保留**。`due` 取 `TimerExtRecord.due_time`、`now`
   取会话钟 `family_now()`（族 1 `now_040`，既有入口不另造钟）。
   显式 `live_remaining_override`（vt+0x18 直对拍注入面）沿用既有约定，
   有值时替代 `due − now`。
4. **暂停/未启动支**：FUN_6f215560 深体未取（沿留）——产品用模型能明确提供
   的剩余 `TimerExtRecord.paused_remaining`（`[timer+0x50]`，PauseTimer 保存
   时值）→ `elapsed = soft_sub(timeout, paused_remaining)`。无扩展记录
   （CreateTimer 后从未启动）＝产品零态，返回 0.0。
5. **体内零钳形**：不 min/max/clamp；与 `TimerExtRecord::remaining/elapsed`
   既有 `max(0.0)` 钳位**分开**——后两者供 E-0327 对拍调用方，保持原约定
   不动；本 native 走独立读数式。
6. **未决（不改证）**：FUN_6f215560 出参深体；原版时间源结构
   `node+0xc→+0x40` 的会话装配站（写方）；未启动定时器的引擎 remaining
   实际值（产品取零态）。均登记移交取证窗。

## 验收输入与预期

| # | 入口 | 输入 | 预期 |
|---|---|---|---|
| 1 | `try_call("TimerGetElapsed", [无效句柄])` | 未注册句柄 0x7777 / 空参 0 | REAL 位型 0x00000000（0.0） |
| 2 | 正常 native：CreateTimer→family_now=2.5→TimerStart(t,10,false)→family_now=5.25→TimerGetElapsed | (timeout, due, now)=(10, 12.5, 5.25) | 2.75（0x40300000） |
| 3 | CreateTimer→family_now=0→TimerStart(t,10)→family_now=5.75→PauseTimer→TimerGetElapsed | timeout=10，显式 remaining=4.25 | 5.75（0x40B80000） |
| 4 | TimerExtRecord 显式注入 timeout=0.3/due_time=0.7/running=true；family_now=0.1 | (0.3, 0.7, 0.1) | **0xBE999998**（−0.2999999523162842，负结果保留） |

**勘误登记**：上表 #4 的位型以 emu 摘要 E1b 字节为准（`bits=989999be` 小端＝
0xBE999998，十进制 −0.2999999523162842）；`e0231.md` JGAP-EV 增补文字写作
「0xBD999998」为笔误（0xBD 段值≈−0.075，与同行十进制自相矛盾）。本窗按
0xBE999998 落码与断言，勘误写进消费注记，不改证据取证正文。

## 实现范围

- `crates/war3/src/script_runtime/tick_exec/native/timers.rs`：`TimerGetElapsed`
  正常臂＋私有读数核 `timer_elapsed_e0231`（soft_sub 两段）。
- `crates/war3/src/tick_consumers.rs`：`timer_get_elapsed_e0231` 文档注记更新
  （函数体透传形保留；真核落在 tick_exec，避免误导）。
- `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`：旧拒绝断言改正向（桥面
  四条验收向量＋VM 面不再中止）；表内取样/表外名两类拒绝用例保留。
- `crates/war3/tests/tick_runtime_e0231.rs`：仅注释一句（解析门 helper 形不变）。
- 共享文档：`docs/evidence/e0231.md` 消费注记、`docs/EVIDENCE.md` E-0231 行
  token、`docs/TRACKS.md` TR-BATTLE 行头插、`.zcode/plans/battle-parity-ledger.md`
  R130 节——四份工作树均为陈旧基，按 HEAD 字节＋本窗增量构造 BLOBFILE。
- 不触碰：输入选择/HUD 肖像/选圈渲染/光照/world_entry 环境帧接线（各归其窗）；
  `TimerExtRecord` 语义与他窗消费面。

## 验证口径

定向：`jass_tick_exec_e0211_e0231`＋`native_coverage_audit_e0211`＋
`tick_runtime_e0231`＋`cargo check -p war3`；触及 EVIDENCE 索引后补跑
`evidence_index_format` 隔离树。**全量未跑（多窗口令 2026-12-05）**。

## 实现与验证结果

（2026-12-07 收刀回填）

- **落码**：`tick_exec/native/timers.rs` 正常臂接 `timer_elapsed_e0231`
  （句柄表＋`TimerExtRecord` 双门 miss→0.0f；运行支
  `soft_sub(rec.due_time, family_now())`→`soft_sub(rec.timeout, remaining)`；
  暂停/未启动支对 `paused_remaining` 同式外层软减；`live_remaining_override`
  优先；`TimerExtRecord::remaining/elapsed` 既有零钳位未动）。VM 面
  `call TimerGetElapsed(t)` 不再中止。`tick_consumers`/`tick_exec.rs` 注释
  改为「解析门透传＋真核在 timers」；`world_entry.rs`/`world_events.rs` 审计
  串同步改述（各 1 行）。
- **定向测试（实际输出）**：`cargo test -p war3 --test
  jass_tick_exec_e0211_e0231` → **19 passed; 0 failed**，含
  `timer_get_elapsed_reads_elapsed_e0231`（无效句柄 0x00000000／空参 0／
  运行 (10,12.5,5.25)→2.75=0x40300000／暂停 timeout10+remaining4.25→5.75=
  0x40B80000／精度 (0.3,0.7,0.1)→0xBE999998）与改写的
  `unsupported_natives_fail_structured`（表内取样＋表外名两拒例保留）。
- **未完成项（他窗在途编译中断，非本窗改动）**：`native_coverage_audit_e0211`
  与 `tick_runtime_e0231` 两套在重试时被他窗在途编辑的
  `game_hud/portrait.rs`（BarOp/E0308）与 `world_runtime/unit_anim/lifecycle.rs`
  编译错误阻断，未取得运行输出；本窗 `timers.rs`/测试文件自身已随上述绿跑
  编译通过。**后经复跑已全绿（见下「复跑记录」）**。
- **共享文档（收尾核对与去重）**：提交 `9f8372b0` 已含本窗四份共享文档增量
  （e0231.md 消费注记、EVIDENCE E-0231 行双 token、TRACKS TR-BATTLE R130 头插、
  台账 R130 节，均按 BLOBFILE 自 HEAD 字节构造）。本场续跑在其后按 HEAD 重建工作树
  并重写同义 token，形成与已提交版本重复：核对后 `git checkout` 回退
  `docs/EVIDENCE.md`／`docs/TRACKS.md`（措辞差异无信息增量，不留 churn）与
  `docs/evidence/e0231.md`（重建后与已提交 blob 逐字节相同），台账删去重复的
  R130 节、只在已提交节内补最终验证数字。工作树最终差异＝台账 1 行＋本记录。
- **全量未跑（多窗口令 2026-12-05＋用户 2026-12-07 令「只跑当前窗口的修改测试」）**。
- **复跑记录（本轮，主树实跑）**：`jass_tick_exec_e0211_e0231` **19 passed;
  0 failed**；`native_coverage_audit_e0211` **15 passed; 0 failed**（零 native
  表变动）；`tick_runtime_e0231` **25 passed; 0 failed**；同域
  `battle_player_trig_geom_e0327` **6/6**、`trigger_journal_e0211_e0231`
  **5/5**；`evidence_index_format` **5/5**（EVIDENCE 增量后）。合计 75 断言面
  全绿。期间三度被他窗在途编辑打断（`portrait.rs` BarOp/E0308、
  `portrait/busy.rs` E0533 `BusyOp::LoadChain` 结构体变体改造）
  ——待其落定后复跑，未用隔离整树构建绕行（用户 12-07 令「只跑当前窗口的
  修改测试」）。**全量未跑（多窗口令 2026-12-05）**。
