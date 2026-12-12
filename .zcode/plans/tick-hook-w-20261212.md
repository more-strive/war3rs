# TICK-HOOK-W：WSIM 池域 (l) 伴队 → tick 域执行位接线消费窗（2026-12-12）

对局线纯消费窗。零新 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、
零视觉判读；基准哈希动前实跑一致（`War3.exe 487622df…5e0f2` /
`Game.dll e04d1716…0c3a`）。开工 `cargo check -p war3 --lib` EXIT=0（FMT-W 收编后
主树 lib 编译已恢复，未走隔离树配方）。

## 目标

R246 沿留「tick 路钩接（`tick_consumers` 域外＝既有 `tick_exec`/`world_events`
接线位，本刀文件域不含）」的移交面：WSIM 池域（三 (l) 伴队，`request_queue.rs`
「执行域 join」/`async_idle.rs` 泵承载）到 tick 域（`script_runtime::tick_exec`）
的执行位接线，落在本域窗。副面（面 B）＝`tick_exec/state.rs`
`unregister_cheat_command` doc 陈旧句（「原语自身语义未取证＝沿留」）按 E-0279
增补⑲① 定谳收口（零行为）。

## 证据 ID（全部在档；零新取证）

- E-0231：事实 G（三键 handler／`FUN_6f34d3d0`→`FUN_6f3617d0`→`>3.0`→
  `[CGameUI+0x258]==0`→`FUN_6f02eef0`，idle-observers=Closed）；事实 J（族对象/堆/
  节点布局）；事实 L（泵 asm 全录：门 `[mgr+0x3c]`＋量子钟 `0x6fbb82d4` 循环＋尾段门
  `0x6fbb81d4`）；增补（WSIM-EV）§WS3（四族 walk/步进/fire 有序表；族2=0x6f037190、
  族3=0x6f037140 消歧）；§WS10（七队列×走查宿主全景：族1(l)=+0x44／族2(l)=+0x68／
  族3(l)=+0x110）；增补（WSIM-EV4·R230）§WS12（泵 699B／三中继壳／walker 族身份体／
  三 (l) 队身份表）；WS20（`0x6f034f90` 族1／`0x6f034fd0` 族3／`0x6f035010` 族2 四体重基
  体字节级同构）；WS23/WS32（`request_queue` 弹环/fire 门/重插臂/池 free 尾段）。
- E-0250：事实 H/L（运动域 `FUN_6f02eef0` 为 AsyncIdle 下游、GameTick 门体不直驱）。
- E-0279：增补⑲①（注册原语 `FUN_6f179ce0`/写表体 `FUN_6f179d50` 主表 GetOrAdd 覆写；
  注销原语 `FUN_6f179e60` 遍历匹配键 `[节点+0x40]`＝回调指针、未注册零命中零操作幂等）。
- 期望值源：`evidence/summaries/e0231-ws12-static.txt`（sha256 `2b3ee3b2…dbc272`，
  93/93）＋`e0231-ev3/ev8b` 系站表；常量表单一源＝`tick_consumers`（WS3_FIRE_CHAIN/
  WS10_QUEUE_WALK_HOSTS/TIMER_FAMILY_PAIRS）、`request_queue`（FIRE_GATE_FAMILIES）、
  `async_idle`（WS12_LANE_BODIES）——本刀零复制、逐值 const join。

## 闭合判定（开工对账第一步）

| 面 | 判定 | 依据 |
|---|---|---|
| 主队四族 fire→执行位 | **已处置**（R228 GAME-TICK-W 在档） | `tick_exec::family_dispatch_lane`（族2/3 vt+0x48 委托单源／族4 直调 `prmaps_patrol`）＋`execute_family1_fire`（族1 分发站）——`request_queue` 模块头「执行域 join」三项全部有接线位 |
| (l) 伴队泵触发点 | **闭合** | 事实 G 链（handler→累加器→3s→`[CGameUI+0x258]`→泵）已 Closed；泵体 §WS12 体级；两走查宿主（泵/重建体）在档 |
| (l) 队 fire→族执行位身份 | **闭合** | §WS12「walker 是族身份体、队列是 ECX 选择」⇒ (l) 队走同族弹环/同族 fire 门/同族派发槽；本刀以 lane→族 join 逐值锁（shell/walker/弹环/重基/重插臂/派发槽偏移） |
| handler→泵实参 dt 来源 | **不闭合** | `0x6f34d3d0` 无 Ghidra 过程（REA 反编译 invalid_request），实参未逐句 ⇒ dt/推进量/门/暂停一律**显式供给**，不给缺省秒数（零猜） |
| 族1(l) 派发执行 | **不闭合** | 分发站点火目标＝`[node+0x18]`，解析域为**每队 seq→订阅者**（引擎序号计数器在队列对象内）；产品订阅表是主队单表 ⇒ (l) seq 与主队可撞值，撞值解析＝证据不支持的跨队误配 ⇒ 本域对族1(l) **零派发**（只落到期边＋执行位身份） |
| 族2/3(l) vt+0x48 真体 | **委托在档** | 真体唯一 `CBhPoProjectile slot18=0x6f120440`，执行域单源 `motion_dispatch`（R226 同口径：(l) 队同形委托登记、本域零执行） |
| (l) 队内容注册面 | **不闭合**（沿留） | `async_idle` 模块头既有登记（内容侧＝WSIM-EV4 未闭合；族1(l) 内容未证） |

结论：**结构性闭合部分落码接线，两处不闭合登记未决、零猜**（R218/R202 降级先例
不整体适用：主链闭合，只余实参供给与目标域两面）。

## 实现范围

1. 新件 `crates/war3/src/script_runtime/tick_exec/pool_fire.rs`
   - `POOL_LANE_FAMILY`（lane→族索引＝同序）、`ASYNC_IDLE_L_QUEUE_ROWS`（§WS10 (l) 行
     ＝主队行+1）、`FAMILY_PAIR_ROW`（族→`TIMER_FAMILY_PAIRS` 行＝[0,2,1]，WS20 体级）；
   - `PoolFireExec`（DispatchStation／VtSlot48）、`PoolLaneExec`、`pool_lane_exec(lane)`
     ——六源 const join（WS12×WS3×WS10×FIRE_GATE_FAMILIES×TIMER_FAMILY_PAIRS），
     测试逐值锁，零复制；
   - `PoolFireRecord`／`PoolFireTickReport`；
   - **`TickExecDomain::on_async_idle_pump(cgameui_258_zero, AsyncIdlePumpInput)`**
     ＝tick 路钩接入口：handler 门拦截＝零泵步零边；门开＝泵步→量子趟（轮序×族
     1(l)→2(l)→3(l)）→尾段趟，每 fire 落 `TimerFire` 边＋记录，族2/3(l) 追加
     `FamilyDispatch` 边（'(l)' 队身份列＝主队/伴队可分），族1(l) 不发派发边。
2. `crates/war3/src/script_runtime/tick_exec.rs`：`mod pool_fire`＋`pub use` 六项＋
   `TickExecCore.async_idle_pump` 字段（三 (l) 队堆态＋纪元钟；与主队 `timer_domain`
   同形对称、单一持有者）＋`TickExecCore::new` 初值。
3. `crates/war3/src/script_runtime/tick_exec/state.rs`（面 B）：`register_cheat_command`／
   `unregister_cheat_command` doc 按增补⑲① 定谳更新（注册＝同键 GetOrAdd 覆写；注销＝
   回调指针匹配全链摘除、未注册零命中静默幂等；产品名集合承载与引擎匹配键的
   不可区分差异面如实保留）——**零行为**。
4. `crates/war3/src/world_runtime/world_sim_sub/request_queue.rs`：模块头「tick 路钩接
   （域外／本刀文件域不含）」陈旧句按本刀收口改写（指向 `tick_exec::pool_fire`，
   注明族1(l) 目标域沿留）——**零行为**（该文件仍零行为面）。
5. 新测试 `crates/war3/tests/tick_pool_fire_hook_e0231.rs`（8 测，见下）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 新套件 `tick_pool_fire_hook_e0231` **8/8**（h1 lane→族执行位 join 逐值／h2 执行槽 0x0c·0x48／
  h3 `[CGameUI+0x258]` 拦截零泵步零边／h4 三 (l) 队 fire 记录＋journal 边（族序＋'(l)'
  队身份）／h5 族1(l) 零派发（只 `TimerFire` 边）／h6 尾段趟驱动（量子 0 轮）／
  h7 lane 暂停位逐 lane／h8 GameTick 泵不跨驱 (l) 队）。
- tick 域定向回归：`tick_runtime_e0231` **33/33**、`jass_tick_exec_e0211_e0231` **40/40**、
  `battle_misc_ui_flow_e0328_bridge` **14/14**、`battle_wsimsub_e0231` **100/100**
  （WS3/WS10/g3/g4 lane join 与 (l) 队面 0 红）、`trigger_journal_e0211_e0231` **5/5**。
- `cargo check -p war3 --lib` EXIT=0（零新告警）；`rustfmt --edition 2021` 触及五件
  `--write` 后 `--check` 幂等 EXIT=0。
- 行尾守恒：`tick_exec.rs` 纯 CRLF 847→865（+18 行；rustfmt 曾翻 LF，按行尾守卫
  配方还原纯 CRLF 后 `--check` 复核过）、`state.rs` 858→877 纯 LF、
  `request_queue.rs` 1381→1389 纯 LF、新件两件纯 LF。
- 执行通道说明：本机 `target/` 内新链 exe 执行一律 code 5（环境既知：`tick_runtime_e0231`
  同样 code 5＝非代码红），按在档配方把测试 exe 拷出后执行取实际输出（上列计数全为该
  通道实跑结果）。

## 未决项 / 沿留（移交）

1. **handler→泵实参 dt 来源**：`FUN_6f34d3d0` 体未反编译（Ghidra 无过程）；现按显式
   供给承载（`AsyncIdlePumpInput.dt`／`epoch_clock_advance`／`lane_src_048`／
   `lane_paused`），引擎侧传值未证＝不推导。
2. **族1(l) 分配目标域**：每队 seq→订阅者映射（`[node+0x18]` 解析域）未建模；产品
   主队单表禁跨队复用（`POOL_FAMILY1_L_TARGET_DOMAIN_UNWIRED` 文案钉）。
3. **(l) 队内容注册面**：族1(l)/族2(l)/族3(l) 内容侧未证（async_idle 模块头既有沿留）；
   `rebuild_flush` 重建冲刷执行域接线另窗。
4. **接线调用点**：`on_async_idle_pump` 的运行时挂接点＝`tick_runtime` 的
   `ClockEvent::AsyncIdleTick` 分支（现 `motion_due_batch` 钩面）与 `world_entry::drive`
   桥——两处不在本窗允许触碰面（tick_runtime.rs／world_entry 域），归其域窗接线。
5. `world_events` 三态表族1(l)/族2(l)/族3(l) 行「执行位」列可升格（现 Pending＋内容沿留
   文案仍不失效）——`EVIDENCE.md`/`TRACKS.md`/台账/tr-battle 本窗零触碰，归收班窗。

## 账目与纪律

- 触碰面：`crates/war3/src/script_runtime/tick_exec/{pool_fire.rs(新),state.rs,..}`＋
  `tick_exec.rs`＋`world_runtime/world_sim_sub/request_queue.rs`＋
  `crates/war3/tests/tick_pool_fire_hook_e0231.rs`（新）＋本记录。
- 零触碰：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/tracks/tr-battle.md`、
  `.zcode/plans/battle-parity-ledger.md`（battle 台账）、`e0340/e0250/e0256/e0219/e0261`
  与 `e0341`（并行取证窗域）、menu 台账/tr-glue。本窗未占台账轮号（号位归台账窗）。
- 他窗在途件零触碰零卷入；共享 Git 操作用 `scripts/window_stage.py`（sentinel --fix
  ＋按件 commit）。
