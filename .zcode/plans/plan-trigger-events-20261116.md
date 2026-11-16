# 触发器事件源刀面（2026-11-16）

## 目标

把已证触发器事件源接入 TriggerHost 的可审计消费面：事件注册、监听（族1
节点）、触发顺序（证据序）、重入行为逐边落 journal；建立回放测试。源侧
按证据三态分类登记（已证源/结构模型/未证事件），未证事件维持
Pending/Unsupported，不凭 JASS API 名序猜任何顺序。

## 证据 ID 与查库结论（开工全库核对）

- **E-0211**（docs/evidence/e0211.md + summaries/e0211p-trigger2.txt、
  e0231-timerdomain.txt §2）：增补P M②=注册族 21 native 五步链+键算术
  0x80200+枚举+七值域门+分发站 FUN_6f27b0b0 逐门+点火体 FUN_6f27c020；
  增补Q P①=源侧 walker 定谳 **FUN_6f0370f0（族1 fire 体，[node+0x18]
  vt 槽3=分发站同槽）**——TimerEvent 键 0x80204 双通道
  （TriggerRegisterTimerEvent 订阅体 FUN_6f25cce0→FUN_6f0437e0 /
  TimerStart ④自订阅 FUN_6f22c070）；增补Q 续二+af..ai=0x80268
  GameState 固定键（激发=VM 写监视回调 B FUN_6f269860，匹配语义未证）；
  增补S=P②/P③/P④ 收窄（boolexpr 子树求值/kind 映射/双单元写方未闭——
  条件在档评估=结构化停）。
- **E-0231**（docs/evidence/e0231.md）：事实G=三事件键 handler 链+四步
  walker；事实J=四族最小堆（键=[node+4] float+序号 [node+0x14] 平键
  tiebreak——**触发顺序证据序**）；事实K=无独立 JASS tick 执行站+
  TimerStart 双通道+GetExpiredTimer 槽 5 读回；事实A 尾四体/ae 定谳 4/
  刀10=GameEvent 两发射站在档（FUN_6f266ae0→0x80300、FUN_6f266b00→
  FUN_6f266e10(0x80303,0)）但**消费链未建模**；v..ad 四问②=VM 双回调
  =变量/数组写监视非 tick 执行站。
- **现状**（src 盘点）：trigger_host.rs（对象域+M① 真折算）、
  trigger_events.rs（21 注册族+registry+dispatch 逐门）、tick_exec.rs
  （TickExecDomain：GameTick 泵→族1 fire→分发站→动作环→帧栈真执行，
  Timer 双通道已接线）、tick_runtime.rs（世界 journal+ScriptTick 摘要）、
  world_events.rs（消费侧三态档）。

## 源侧三态定谳（本刀分类依据，写入 world_events::trigger_sources）

- **Closed（唯一）**：TriggerRegisterTimerEvent——源=族1 fire 体
  FUN_6f0370f0（增补Q P①）骑 GameTick，产品 tick_exec 已真执行。
- **Pending（链/域静态在档，消费语义未取——产品无自主激发面）**：
  GameStateEvent/VariableEvent（写监视回调 B 激发面在档，名查/limitop
  匹配未证）、GameEvent（两发射站在档 0x80300/0x80303，发射→订阅族
  派发链未建模）、PlayerEvent/PlayerStateEvent/PlayerChatEvent/
  PlayerAllianceChange（玩家域发射面未取）、DialogEvent/
  DialogButtonEvent（E-0089 域在档发射体未取）、TimerExpireEvent
  （对象参数族订阅体源侧未逐——族1 定谳仅证 0x80204 双通道）。
- **Unsupported（源=无证据域，红线不实现）**：PlayerUnitEvent/UnitEvent/
  FilterUnitEvent/UnitStateEvent/DeathEvent/UnitInRange/EnterRegion/
  LeaveRegion/TrackableHitEvent/TrackableTrackEvent（单位行为/进出判定/
  交互域零证据——world_events GAME_TICK 表 Unsupported 四项同源）。

## 实现范围（文件白名单）

- `crates/war3/src/script_runtime/tick_exec.rs`：触发器事件 journal
  （Registered/RegistrationRejected/Family1Armed/Tick/TimerFire/
  Dispatched/ActionRun/TimerHandlerRun/ReentrantDrain/HostRun 单调 seq
  逐边落档）+`ReplayStep`/`replay` 确定性回放面。
- `crates/war3/src/world_events.rs`：`trigger_sources()` 源侧三态登记档
  （21 行与 REGISTRATION_FAMILY 名集对合）+jass-tick-execution 链文补注。
- `crates/war3/src/tick_runtime.rs`：ScriptTickSummary 文档注（逐 fire
  明细=执行域 journal）——零行为改动。
- `crates/war3/tests/trigger_journal_e0211_e0231.rs`（新）。
- `docs/evidence/{e0231,e0211}.md`、本档。

零新 REA job（纯消费）。不动 trigger_host.rs 行为面、不动渲染/页面码、
不动 world_entry（车道报告已承载 TickExecReport 逐 fire 明细）。

## 未决项（本刀不闭）

- P②/P③/P④（条件评估边界——条件在档触发器=EvalBlocked 结构化停）。
- GameEvent/GameStateEvent/VariableEvent 激发链运行期面（消费方未建模）。
- 引擎族对 walker「边弹边执行」vs 产品「收集后执行」的交错性未证——
  动作内新挂 timer 到期=下一泵（产品结构如实承载，不猜引擎交错）。
- 单位/区域/交互事件源（Unsupported 红线——世界模拟本体未决①）。

## 验证结果（收刀回填，2026-11-16）

- **验证环境**：冻结 worktree（HEAD 5cfac36f+本刀文件单变量+testdata
  junction；隔离 CARGO_TARGET_DIR）——主树他窗在途（entity_store 破编译
  +trigger_host/tick_consumers battle 面在途改动）不入场不代修。
- **新套件** `trigger_journal_e0211_e0231` **5/5**：①全链 journal+同 due
  触发序（三监听同到期：fire 边序=注册序〔堆平键 node_seq 升序钉死〕+
  分发序=注册序+trace=123+Registered/Family1Armed 字段逐项〔键 0x80204/
  源句柄域/due=族时刻+timeout〕）②嵌套 TriggerExecute 重入（trace=123
  ——A1 内嵌套 B1 即时执行先于 A2；ReentrantDrain 边位置钉死）③回放
  确定性（同程序同带双跑 journal 全量相等+定时器域/注册表/hits 同值；
  带含门关帧/暂停帧/周期重臂/SetEvalKinds）④门/暂停/结构化拒边（门关
  帧零步进+暂停帧推进照走零 fire+三次拒各落 RegistrationRejected+值域
  内 0x100 注册键=0x80300 对合已证发射站键）⑤源侧三态档钉死（21 行名
  集与 REGISTRATION_FAMILY 对合+三态分类逐行+chain/evidence 非空）。
- **产品勘正（刀中实证）**：trigger_host 单队列形——嵌套 TriggerExecute
  的 0x15 尾排空**误吞外层 fire 环余留动作**（trace 132≠123 实测暴露）；
  勘正=pending（嵌套环）与 ring（fire 环）两队列分立（引擎=每触发器
  独立动作链表各走各的动作环 FUN_6f27a5e0）。trigger_events 套件四处
  fire 通路断言随之改 pop 形（10/10 复绿）。
- **回归**（冻结树）：jass_tick_exec 10/10+jass_trigger 5/5+
  trigger_events 10/10+tick_runtime 25/25+world_entry_script 8/8（Booty
  Bay 语料冒烟含）+worldclock 13+netsession 11+world_entry 10+
  entry_cmdqueue+frame_driver 9+runtime_assembly 10+jass_compiler 30+
  jass_runtime 14+jass_stream 19+jass 7+evidence_index_format 5+**lib
  285** 全绿；`cargo check -p war3 --all-targets` 本刀文件零警（余警
  10=非本刀基线族，本刀顺带以 mod allow 吞 tick_runtime_e0231 双编译域
  4 条历史族布局锚警）；rustfmt 七触及文件 clean。
- **多窗实录**：本刀期三窗并发（P2 战斗窗 trigger_host battle_notices/
  tick_consumers BattlePendingEvent、P2 寻路窗已收、config/main natives
  窗 e0211.md 在途注记）——trigger_host 为共享混窗文件，提交走 HEAD+本
  刀段直造 blob 外科形（battle_notices 段不卷入）；tick_exec 本刀期零
  他窗落盘（MapHostState 未及主树，卷入风险在档由彼窗重放协议承载）。

