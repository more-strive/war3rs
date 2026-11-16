# 计划：tick_runtime 接线泵——GameTick 真实驱动 JASS/Trigger/Timer 执行域（2026-11-16 P2 纵向窗）

## 定位

P2 本地游戏全链·阶段 2（最小单人地图世界循环）第一刀。GameTick 消费执行链班
（f8b08044+f65c3ce0）沿留下刀：**tick_runtime 接线泵**——TickExecDomain 执行域
接入世界帧驱动路径，GameTick 子步真实推进定时器四族→族1 fire→分发站→点火→
动作环→JASS 帧栈执行，journal 可审计。纯消费零新 REA job。

阶段 1（WaitWorld→Live 证据链）状态核对：静态面已闭合（live_state 5bc252c2：
LiveObservation 三域判据+来源纪律+HeadlessSelf 一票否决）；**LiveObservation 真实
采集=本机禁跑环境阻塞（归他机/用户）**，本窗不重复取证、不伪造观测、PLAYABILITY
恒假红线沿守。

## 证据契约（全部在库，先查库后开刀）

| 实现件 | 证据锚 |
|---|---|
| GameTick 桩 FUN_6f34d430→门 FUN_6f02efc0→四步→四族 fire | E-0231 事实G/J |
| 族1 fire walker FUN_6f0370f0（vt 槽3=分发站进入槽） | E-0211 增补Q（P① 定谳） |
| 分发站 FUN_6f27b0b0→点火 FUN_6f27c020→动作环 FUN_6f27a5e0 | E-0211 增补P M②/M④ |
| 条件聚合 FUN_6f279170/FUN_6f278bb0 真执行 | E-0211 增补P M①（刀1 已落） |
| Timer native 五体+TimerStart 双通道注册 | E-0231 事实K |
| config 于 Instance 建立（FUN_6f1e99f0，〈init〉先行各 300000）/main 于世界启动期（FUN_6f1ef710） | E-0211 J3 |
| 执行域本体（桥+域+泵） | tick_exec.rs（f65c3ce0，本刀只接线不改语义） |
| 单一定时器管理器域（DAT_6fbb82bc 单例） | E-0231 事实G（四步 stepper 唯一） |

## 刀面

1. **enabler**：`boot.rs` CompiledProgram 全借用化（words/loaded/symbol_names →
   `&'a`）——车道持有所有权件、帧内零克隆装配程序件；`compile_product*` 适配。
2. **tick_exec.rs**：借用机械适配+`run_named_full`（run_init/op_limit 参数化——
   config 走 run_init=true 引擎形）。
3. **tick_runtime.rs**：`WorldTickHost::script_game_tick(paused, now)` 默认钩
   （None=无车道）+`ScriptTickSummary`+`JournalOp::ScriptTick`+dispatch_event 双轨
   ——**执行域车道在场=定时器域由执行域单一推进（单例纪律），缺席=既有形状面**；
   门读数单一（tap 先行不变）。
4. **world_entry.rs**：`ScriptLane{words,loaded,symbol_names,domain}` 链字段+
   `install_script_lane`（装载遍校验）+`script_boot_config`/`script_run_main`
   （J3 锚薄面）+`script_run_named`（宿主推进面）+frame 内 ChainHostBridge 车道
   接线+`last_script_ticks` 审计面+MISSING_INPUTS 联动改写。
5. **world_events.rs**：jass-tick-execution Pending→Closed（链级已接线真执行；
   native 覆盖边界=Unsupported{fn_va} 结构化停注记）。

## 最小真实输入/输出事件序列/状态快照

- 输入：合成 JASS（TimerStart/TriggerRegisterTimerEvent 注册+动作全局副作用——
  tick_exec 班同形）经 `#[path]` 编译器装配；Booty Bay 真档三文件冒烟
  （load_script_unit+编译+lane 装载+boot）。
- 序列：frame(ts)→时钟泵→GameTick 子步→tap 门→ScriptTick 边（摘要：族1 fire/
  触发器通路/timer 通路/动作数/结构化停数）→CommandPumpFrame 既有序不变。
- 快照：`last_script_ticks()`（逐子步 TickExecReport——fires/dispatch/action_runs）；
  全局副作用经 script_run_named("read_*") 读回。

## 红线沿守

- 世界态 Playing 永不映射 Phase::Live；playability 恒假（缺口清单仍在）。
- 无车道=形状面（既有测试零变化）；有车道=零形状双步（单一定时器域）。
- 未支持 native/条件 P②/P③ 结构化停不静默；族2/3/4 形状记账零执行。
- timer now/gate/paused=读数显式供给（写方未证=未决⑧），本刀不猜值源。
- 不动 bin/war3_game（now 供给策略=显式输入面，归下刀）；不动 frame_driver
  （链级证明已足）。

## 未决项（本窗登记）

1. P② boolexpr 子树求值体（条件在档触发器=结构化停）——归取证窗。
2. P③ kind 0..6↔ctor 写值映射（双 kind 字段=显式输入）。
3. P④ trigger +0x48/+0x64 双 CAgentPtr 单元写方。
4. tick_exec 班未决 4..9（动作链插入位/TimerGetElapsed 体/槽23 销毁链/到期域写方/
   +0x48 值源/timer 类布局）沿留。
5. config/main 与 begin_world 十三段的自动序（引擎在段 11/世界启动期内；产品=
   显式宿主动作，自动接线待 WorldStartHost 回环设计）。
6. bin 级 e2e（真档图+脚本车道+帧驱动 now 供给策略）。

## 验证口径

触及套件+同域回归：world_entry_script（新）+entry_cmdqueue+world_entry_e0231+
tick_runtime+trigger_events+jass_tick_exec+jass_trigger+jass_compiler+jass_stream+
jass_runtime+jass_e0211+frame_driver+game_session+index_format+lib；
`cargo check -p war3`+rustfmt 触及叶；冻结树仅当主树被他窗在途挡。

## 收刀记录（2026-11-16）

- **交付**：接线泵全链落地——CompiledProgram 全借用化（boot.rs；compile_product*
  →load_product 分责）×tick_runtime 双轨（script_game_tick 默认钩+ScriptTickSummary
  +JournalOp::ScriptTick；门读数单一 tap 先行）×world_entry ScriptLane（install/
  boot config〔run_init=true J3 形〕/run_main/run_named/script_exec_mut+last_script_ticks
  逐子步审计）×world_events jass-tick-execution Pending→Closed（tick_runtime/
  trigger_events 三处钉值同步）。
- **单一定时器管理器域纪律落地**：车道在场=执行域单一推进，journal 零 TimerFired
  形状边（e2e 断言钉死）；无车道=既有形状面零变化（回落测试）。
- **e2e（6/6）**：TimerStart 通路（frame→fire→handler 帧栈执行+槽 5 读回+全局副作用）/
  触发器通路（真评估 M①+动作序=添加序）/P② 链级结构化停（EvalBlocked 0x6f278bb0）/
  无车道回落/暂停位门/Booty Bay 真档冒烟（三文件编译 native_decls≥780+车道装载+
  〈init〉结构化停 **ConvertPlayerColor @0x6f1db850**+config 结构化停——禁静默红线
  产品实证，钉值语料确定性）。
- **验证**（冻结树 war3rs-fz-tickexec=HEAD 451c71e3+本刀文件单变量；主树 P1 输入窗
  +render 接线窗在途破编译不入场——LNK1104 一次重试过）：world_entry_script 6/6+
  tick_runtime 25+trigger_events 8+world_entry 10+entry_cmdqueue 5+frame_driver 9+
  game_client_entry 4+game_session 8+jass 六套件 81+index 5+lib 220 全绿；check 零警；
  rustfmt clean（冻结树应用后回拷）。
- **登记**：e0231.md 消费注记+TRACKS TR-BATTLE 行+EVIDENCE E-0231 行开发列「刀14」。
- **坑则两则**：mklink 经 Git Bash 需 MSYS_NO_PATHCONV=1+整命令引号（裸 //c 形吞命令
  只出 banner）；last_script_ticks=末帧语义——断言 fire 明细须把 fire 帧排为末帧。

## 取证刀记录（2026-11-16 同窗第二刀：E-0211 增补S——P②/P③/P④ 收口尝试）

- **产出**（10 job 37 调用共享热桥 5464，零 isError）：类型 tag 全谱（bExp/bAnd/
  +bOr/bNot/+flt/tcnd+父 tag；类名 CBooleanExpr 族单名=单类+数据驱动）+创建链
  全形（生成器槽7+操作数 +0x24/+0x28+叶 code-id 缓存）+boot 注册形（6f0308c0
  节点 {+0x78=EDX} 侧证）+kind 驻留定谳（七编码读写/直比全零+disp8 簇扫仅
  6f1e84d0 简形——实例无 per-instance kind，驻留运行期类型/生成器对象）+
  P④ 负观察（6f278820 全体零单元写）+RTTI 关。
- **结论**：P②/P③/P④ 维持沿留但收窄——解锁向量=他机运行期 dump（本机禁跑）
  或 Ipse/Agile 类型子系统整面取证（独立刀候选，邻 E-0231 取证班十八
  CAgentGenerator 域）。消费面零改动（结构化停边界不变）。
- **登记**：e0211s-booltype.txt 摘要+raw×10+jobs×10 入库；e0211.md 增补S+
  EVIDENCE 行段+TRACKS 行；index 锁 4/5=唯一红 E-0236 他窗在途行（归属
  fontwriter 窗，e937c8b3 在案）——本刀行全规则过。

## bin 刀记录（2026-11-16 同窗第三刀：bin 级真档 e2e）

- war3_game `--script`/`--corpus`/`--timer-clock ts`：三文件编译（#[path] 双编译）
  →车道安装→begin_world 后 J3 序引导→逐帧 now 供给+fire 统计；无旗标=输出不变。
- 真档钉值：words=45226/symbols=2241/notes=670；init 停 ConvertPlayerColor@0x6f1db850；
  config 停 SetMapName@0x6f1f5f20；main 引擎码 6 退（null 槽门）；fires=0 如实。
- 验证：bin_script_lane_double_run（双跑同输出+六钉值行+Live/playable 红线）
  7/7+lib 228+域回归 60+fmt clean；主树实跑（lib 已被他窗修复后）+双跑 sha 同。
