# 计划：GameTick 真正消费已闭合的 JASS/Trigger/Timer 面（2026-11-16 写码窗）

## 目标

把已闭合的 JASS VM（编译链+帧栈+重入协议）、Trigger 域（对象/注册族/分发站/聚合器）、
Timer 域（Timer native 五体+四族最小堆+族1 fire walker）接成**真实执行链**：

JASS 脚本（0x15 native）→ CreateTrigger/TriggerAddAction/TriggerRegisterTimerEvent/
CreateTimer/TimerStart 真注册 → GameTick 泵（FUN_6f02efc0 门+四步）→ 族1 到期 fire
（FUN_6f0370f0 vt 槽3）→ 分发站（FUN_6f27b0b0）→ 点火体（FUN_6f27c020：计数→kind 门→
评估→TEST→动作环）→ 条件聚合（FUN_6f279170+FUN_6f278bb0 真折算）→ 动作环
（FUN_6f27a5e0 走序）→ JASS 函数经**帧栈**（0x16/0x27/0x08）真实执行（全局副作用/
GetExpiredTimer 经 ctx 槽 5 读回）。

用户令（2026-11-16）：只改 `crates/war3/src/script_runtime/`、`crates/war3/src/jass/`、
`crates/war3/src/tick_consumers.rs`、JASS/Trigger/Timer 测试、独立计划文件。
**不改** runtime_host.rs / world_entry.rs / frame_driver.rs（tick_runtime.rs/world_events.rs
同属他面不触——接线请求见下）。

## 查库结论（先查库后开刀，零新 REA job）

- E-0211（docs/evidence/e0211.md 全档+摘要 e0211m/p-trigger2/k-compilerchain/j-execchain/l-frame）：
  K/L/M/N/O 编译链+帧栈+0x0f 全闭；增补P M① 聚合器/折算环体级闭、M② 注册族 21 体+分发站链、
  M③ 薄壳、M④ 无中止面、M⑤ 字段表、M⑥ 挂接；增补Q Timer native 五体+P① walker=FUN_6f0370f0
  定谳；面2 GetHandleId 恒等。
- E-0231（e0231.md 刀1-12+取证班 v..ad2）：事实G GameTick 桩→门→四步；事实J 四族结构/最小堆/
  fire 形状；事实K Timer 面全链+「无独立 JASS tick 执行站」；刀11 TimerDomain 形状模型、
  刀12 Timer native 决策面已在库（`src/tick_consumers.rs`）。
- 在库代码：`script_runtime/{trigger_host,trigger_events,stream_vm,boot,compiler}`+
  `tick_consumers.rs`（TimerDomain/timer native 面）——本窗=接线+真执行，零新取证。

## 刀面（按用户推进序）

1. **刀1=条件执行+结构化失败通道**（用户序 4+8 前置）：
   - `trigger_host`：M① 真折算环（AND/OR 并行无短路，kind∈{2,6}→AND；空条件表
     AND=1/OR=0）+聚合器七槽表（case0·2 直返/1 取反/3 差异/4·6 与升/5 或非升/默认 0，
     全支写 [+0x74]）+first 旗（[+0x58]==1）；TriggerEvaluate 从结构化拒升级为真聚合
     （条件在档=P② 结构化停）；Trigger 增 `gate_kind_064`/`eval_kind_048` 双显式输入
     （P③/P④ 边界，默认 0=引擎 kind==0 不评估不执行）；`pop_pending_action_entry`。
   - `trigger_events`：`dispatch` 增 `EvalInput::{Reading,Real}` 双通道（Real=host 真聚合），
     `EvalBlocked` 结果（P② 锚）；**勘正**：[+0x74] 聚合器全支写（原实现只在过 TEST 时写）。
   - `stream_vm`：`NativeBridge::try_call` 默认委派 `call`+VM 0x15 走 try_call+
     `VmError::NativeUnsupported{anchor}` ——未支持 native 结构化失败（禁静默 0 槽）。
2. **刀2=tick_exec 执行域**（用户序 1/2/3/5/6/7）：
   - 新 `script_runtime/tick_exec.rs`：`TickExecCore`（NativeBridge 实现——触发器域
     natives 经 trigger_host、Timer 五体经 tick_consumers 决策面、注册族经
     TriggerEventRegistry、GetHandleId 恒等、其余 native 一律结构化 Unsupported{fn_va}）+
     timer 对象表+ctx 槽 5+族1 订阅目标表；`TickExecDomain`（core+globals+strings 跨泉
     持有）+`on_game_tick`（门→四步→族1 fire→分发站→点火→动作帧栈执行）。
   - `tick_consumers.rs`：`FireReport` 增 `seq`（fire 事件→订阅目标解析；TimerNode 不动）。
   - ctx 槽 5 泵内生命周期：fire 期间置、泉收口清（GetExpiredTimer 读回面）。

## E-ID 绑定表（每分支）

| 实现件 | 证据锚 |
|---|---|
| due=now+timeout / periodic bit0 / 重臂 due=now+period | E-0231 事实J §1+K §2（TimerStart③(timeout,1)） |
| TimerStart 双通道（handlerFunc+0x80204 自订阅） | E-0231 K §2；E-0211 增补Q |
| TriggerRegisterTimerEvent→FUN_6f0437e0(timeout,0x80204,t,periodic,0) | E-0211 增补P M②（FUN_6f25cce0） |
| CreateTimer 生成器槽7/句柄类型1；DestroyTimer 槽23 | E-0231 K §2 |
| GetExpiredTimer 双路（到期域→槽5 读回+重注册类型0） | E-0231 K §2；E-0211 增补Q |
| GameTick 桩 FUN_6f34d430→门 FUN_6f02efc0→四步→族1 fire 槽3 | E-0231 事实G/J；E-0211 Q（walker） |
| 分发站 FUN_6f27b0b0 逐门+ctx 四压{2,4,5,6} | E-0211 增补P M② |
| 点火体 FUN_6f27c020（++→kind 门→评估→TEST→++→动作环） | E-0211 增补P M② |
| 折算环 FUN_6f278bb0 / 聚合器 FUN_6f279170 | E-0211 增补P M① |
| 动作环 FUN_6f27a5e0（走序+槽7 同步执行+返回值不收集） | E-0211 面2/增补M/M④ |
| TriggerExecute 重入排空 / 帧栈 0x16/0x27/0x08 | E-0211 增补M/L（既有） |
| GetHandleId 恒等 | E-0211 面2（FUN_6f1e6ec0） |
| 未支持 opcode/native 结构化 | E-0211 J3（既有 UnsupportedOp）+本窗 native 面 |

## 未决项（本窗登记；补录走查库→投 job→登记循环，归取证窗）

1. **P②** boolexpr vt+0x78 各类型求值体（叶/And/Or/Not 内部求值+短路性）——条件在档
   触发器评估=结构化停（锚 0x6f278bb0）。
2. **P③** kind 0..6↔ctor 写值映射——双 kind 字段=显式输入。
3. **P④** trigger +0x48/+0x64 双 CAgentPtr 单元写方。
4. 动作链插入位（FUN_6f278690 体未取）——走序闭、插入位未证（产品=添加序，沿既有注记）。
5. FUN_6f2148d0（TimerGetElapsed 计算体）——结构化拒。
6. DestroyTimer/DestroyTrigger/TriggerClearActions 槽23/槽13 销毁链体——结构化拒。
7. FUN_6f1e5d70 到期域 [域+0x20] 写方——GetExpiredTimer 产品恒走槽 5 路。
8. [族+0x48] 值源写方/单位——泵 now=读数输入（秒域，GameTick 载荷同域注记）。
9. TimerStart 通道 timer 对象的分发站/fire 门域（timer 类布局未转录）——handlerFunc
   直执行（E-0231 K 执行链注记承载）。
10. tick_runtime/world_entry 接线 tick_exec（GameTick 审计链并轨）=下一窗接线请求
    （本窗白名单不含）。

## 验证口径

触及套件+同域回归：jass_tick_exec（新）+jass_trigger+trigger_events+tick_runtime（timer
面）+jass_compiler/jass_stream/jass_runtime+jass_e0211+evidence_index_format；
`cargo check -p war3`（触及 crate）+rustfmt 触及叶；冻结树配方仅当主树被他窗在途挡。

## 收刀记录（2026-11-16）

- **刀1（f8b08044）条件执行面**：trigger_host 聚合器/折算环真执行（空条件表初值直落+
  P② 结构化停）+TriggerEvaluate 升级+kind 双显式输入字段+dispatch Real 通道+
  「[+0x74] 全支写」勘正+点火头 ++ 先行；stream_vm try_call+VmError::NativeUnsupported。
  **实现期发现**：case4·6=上升沿语义（连续 true 次火 acc==1 → 不过门）——测试表初值
  写错被实现纠出（M① 摘要语义钉定复演）。
  验证：trigger_events 8/8（新 3）+jass_trigger 5/5+域回归 6 套件全绿（冻结树
  HEAD 89c10fd4 单变量）。
- **刀2 tick_exec 执行域**：`script_runtime/tick_exec.rs`（TickExecCore 桥=触发器域
  natives×Timer 五体×注册族×GetHandleId 恒等，其余 native 一律结构化 Unsupported
  {fn_va}；族1 订阅目标表+ctx 槽 5 生命周期+timer 对象表）+TickExecDomain（会话域
  take/restore 分域持久）+`on_game_tick` 泵（门→四步→族1 fire→分发站 Real 评估→
  动作环帧栈逐条执行——M④ 返回值不收集无条件续跑；嵌套 TriggerExecute 经 0x15 尾
  即时排空=嵌套动作环形）+`run_named` 宿主推进面；tick_consumers FireReport 增
  seq/due（FamilyStepReport 撤 Eq——f32 域）。链全通 e2e：TimerStart→泵→fire→
  handler 帧栈执行（副作用+槽 5 读回）/TriggerRegisterTimerEvent→分发站→真评估→
  动作序=添加序/周期重臂续订/P② 结构化停/门与暂停读数/族2·3 形状记账/四类
  native 结构化拒。
  验证（冻结树 war3rs-fz-tickexec=HEAD 89c10fd4+本刀文件单变量）：jass_tick_exec
  **6/6**+tick_runtime 25/25+trigger_events 8/8+jass_trigger 5/5+jass_compiler 30+
  jass_stream 19+jass_runtime 14+jass_e0211 7+index 5+lib 218 全绿；check 本刀文件
  零警（余警=model3d.rs=HEAD 基线）；rustfmt 触及叶 clean。
- **刀中负观察（查库补充，归归属窗）**：`SetPlayerSlotAvailable` 不在 NATIVE_TABLE
  1291 名（增补L 消费注记「config 执行至 SetPlayerSlotAvailable」所引名与注册表
  名不符——常见 BJ 名域差异候选，勿按表外名当在档体）；null 实参经 0x13 槽有效性
  门落引擎码 6（FUN_6f7f30c0==0→码 6 的产品复演，J3 语义钉定佐证）。
- 主树多窗实录：session 期间邻窗落 frame_driver/game_client 等六计划+在途未跟踪件
  （HEAD 523ac715→89c10fd4 推进一次）；本窗全程冻结树验证，主树零触碰他窗文件；
  一次 stash 对照后即封手（多窗在途禁再 stash）。

