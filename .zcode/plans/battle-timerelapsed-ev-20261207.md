# battle-timerelapsed-ev（2026-12-07 纯取证窗：TIMER-ELAPSED-EV 定时器域沿留清账）

## 目标

把 docs/evidence/e0231.md「消费注记（2026-12-07 TIMER-ELAPSED-W，R130 班）」未决移交三件取证定谳，
交付落码契约给后续纯消费写码窗：

1. **①FUN_6f215560 出参深体**：elapsed 读数核（FUN_6f2148d0 暂停支）的被调深体——出参写序与位型。
2. **②原版时间源结构装配写方**：`*(node+0xc)+0x40` 的写方站（CAgentTimer vt+0x18 slot6 remaining
   getter 读 `[node+4]−[*(node+0xc)+0x40]`，jgap-ev-static §Q3 在库）——时间源结构由谁装配、何时初装。
3. **③未启动定时器引擎 remaining 实值**：产品现以零态记录承载——引擎对未启动定时器的
   TimerGetElapsed（0x6f1f8f50）/TimerGetRemaining（0x6f1f8f80）返回面真值定谳。

## 证据 ID 与查库账

- E-0231 增补（JGAP-EV 2026-12-06）§Q3：FUN_6f2148d0 全体 asm＋CAgentTimer vt=0x6f95254c（RTTI 链）
  ＋slot4/6/7 时间源三 getter＋emu E1/E2 位级钉（jgap-ev-static.txt / jgap-ev-emu.txt 在库）。
- E-0327 D1.1/D1.2/D1.5：CTimerWar3 布局（+0x24 内嵌 CAgentTimer、+0x30 node、+0x34 标志、+0x48 timeout、
  +0x4c/+0x50 暂停统计）、TimerGetRemaining 0x6f1f8f80→0x6f215570（暂停/未启动读 +0x50）、ResumeTimer。
- E-0269 补记十：FUN_6f2227f0（PauseTimer 核）＝FUN_6f215560(&out) 队列/节点提取→vt [timer+0x4c](node,1)。
- E-0231 事实J（timerdomain 摘要 §1）：族对象 +0x40=当前时刻（步进推进/复原）、+0x44 tick 计数；
  节点布局 +4=到期、+0x8=timeout、+0xc=时间源结构指针（slot6 读形）、+0x10 旗标、+0x12 使能位、
  +0x14 序号、+0x18 回调目标。
- E-0231 事实K＋§8 勘正：TimerStart 0x6f1f8fe0→FUN_6f22c070 四步；[timer+0x40]=第一内嵌子对象
  （handlerFunc 落子对象+0x24）、[timer+0x44]=第二内嵌子对象 vt 槽0=引擎排程 (timeout,1)、
  [timer+0x24]=订阅链锚。
- 精度勘误（TIMER-ELAPSED-W 登记）：0x6f0528b0 软浮点减 f32 域逐段舍入；精度向量真值位型
  0xBE999998（−0.2999999523162842），不得 f64 朴素算术造预期。

## 资源/REA 依赖

- 目标：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
- 零桥 capstone 通道（配方先例 probe_jgap_ev_static.py；函数边界沿 probe_e0250e_bodies.py 规则）；
  emu 对拍 uc_emu32.py（配方先例 probe_jgap_ev_emu.py）。共享 REA 桥仅在校验空洞时考虑（先 --status 判活）。

## 未决项（开工时）

- 三件移交本身；探针字节级转储后按发现登记。

## 实现范围

纯取证：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零 REA job（查库命中即引，空洞走零桥）。
交付＝e0231.md 增补（TIMER-ELAPSED-EV）节＋EVIDENCE E-0231 行增补 token＋TRACKS TR-BATTLE R142 段
＋对局台账 R142 节＋本记录；探针与摘要双跑同哈希入 evidence/。

## 号位认领

开工（HEAD=3d048bbc）核定对局台账入库末节 R141，本窗初认领 R142；班中 HEAD 前移至 187feccc——
R142（HUD-SESSION-W）先提交保号，本窗让号 R143；**45c55a44（TRIGCLEAR-EV2 窗）与本窗同一窗口期
双让号撞 R143、其先落保号**——本窗 blob 以 187feccc 基构造提交竞速回退其三共享文档增量（R135
记忆「blob 竞速盲区」复发：window_stage CAS 基是提交时 HEAD 非构造时），修复提交恢复其 E-0245 行/
TRACKS 段/台账节并将本窗节改号 **R144**（教训=让号复核须以提交瞬时 HEAD 复验而非构造时快照）。

## 验证结果

- **静态探针** `probe_e0231_timerelapsed_ev_static.py`：**45/45 PASS**→摘要
  `evidence/summaries/e0231-timerelapsed-ev-static.txt`（19,408 B，sha256
  `c16eaabe7103b98db0f0d2eac056a65bfcfd3e193b01b2ee4baaf905fffeee94`）；--write 双跑同哈希＋
  --check 三跑逐字节一致。
- **emu 探针** `probe_e0231_timerelapsed_ev_emu.py`（uc_emu32 真字节）：**29/29 PASS**→摘要
  `evidence/summaries/e0231-timerelapsed-ev-emu.txt`（3,994 B，sha256
  `c609a30eee804b4da7e775337ff102c6edefe5f59747c95b0767bfbc3f5f46f9`）；双跑同哈希＋--check。
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 班前复核吻合。
- **零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零 REA job、零新 E-ID**。
- evidence_index_format：见收班提交后复跑读数（本窗零改 EVIDENCE 索引行列字数面——E-0231 行
  开发 token 30 字 ≤45；若他窗在途行红如实登记非本窗文件面）。
- 全量未跑（多窗口令 2026-12-05；纯取证窗零行为代码面）。

## 三件定谳（收班摘要）

1. **①FUN_6f215560**＝CTimerWar3 通用 remaining 读面（运行支转发 CAgentTimerExtended vt+0x18；
   暂停支 `*out=[+0x50]` dword 直拷）；连带勘误三则（0x6f215570 非入口／+0x24=CAgentTimerExtended
   0x6f952aa0／e0269 补记十「队列/节点提取」读法）。
2. **②时间源**＝族管理器单例 [0x6fbb82bc]；node+0xc 装配写站＝FUN_6f043670@0x6f0436c7
   （TimerStart 每调即装配，链 0x6f0430d0→0x6f043670）；族+0x40 写方＝FUN_6f036e70 双站＋
   步进全形（cand=now+dt 软定点加、推进支回拨值源+fire+尾写余差、空转支 cand）＝事实J 精确化
   ＋勘误候选。
3. **③未启动真值**＝remaining/timeout 0.0f（0x00000000）、elapsed=−0.0f（0x80000000，软减
   0−0 边界位型）；产品零态承载＝引擎真值复刻获证。

## 提交清单

本窗文件：docs/evidence/e0231.md（直列）、docs/EVIDENCE.md／docs/TRACKS.md／
.zcode/plans/battle-parity-ledger.md（三 BLOBFILE 自 HEAD=187feccc）、
evidence/parsers/probe_e0231_timerelapsed_ev_{static,emu}.py、
evidence/summaries/e0231-timerelapsed-ev-{static,emu}.txt、本记录。
他窗在途零卷入：INPUT-W3（game_input/**）、JGAP-EV Q5（tick_exec 域）、TRIGCLEAR-EV2
（e0245.md＋trigclear 探针）、battle_input_e0335c/battle_recycle_guard_e0278 测试件；
登记观察＝TRIGCLEAR-EV2 摘要误置 `evidence/evidence/summaries/`（嵌套目录，非本窗面不代修）。
