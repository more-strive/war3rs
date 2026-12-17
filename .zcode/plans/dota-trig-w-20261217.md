# 2026-12-17 DOTA-TRIG-W 任务记录：DotA 样本 JASS 触发器/计时器回调域消费落码

## 目标

`docs/DOTA_STATUS.md` §2 行「JASS 虚拟机、触发器、计时器」（部分接通）＝「需逐项核对
开局后的回调和状态变化」：在 DOTA-TICK-W 走时面（ec5ef1d2）之上，把开局窗口内「哪些
回调、以什么频率、带来什么状态变化」钉成逐项 headless 断言套件。本刀零产品代码改动；
UI/命令卡接线面、镜头面不取；走时推进面不重做。

## 对账

- 开工 `git fetch` 后 HEAD＝origin/main＝88bde00f（调度基点一致）。前身
  DOTA-TICK-W（sess_ecd35261）idle 已收班、ec5ef1d2 在库；ListSessions 核 DOTA 面
  无同域在跑窗（BUY-W idle 已收班）。
- 盘面在途件只有 DOTA-BUY-W 六件（M ledger/e0310/tr-battle＋?? dota_firstattack*／
  dota_lane_probe_tmp.rs）——零触碰零卷入；本刀临时侦察件名用 `dota_trigw_probe_tmp.rs`
  与之错开，收尾已删。
- `git log` 按 DotA/触发器/回调检索：本任务面（§2 行「逐项核对开局后的回调和状态
  变化」）零消费；dota_tick_e0231 现文明注「回调创建的单位只核了活性计数，身份与
  正确性未核」——即本刀的空档。
- 基准哈希（开工核）：Game.dll e04d1716…0c3a、War3.exe 487622df…e0f2、
  DotA f7bbaad8…140c（套件内语料门同钉）。
- EVIDENCE.md/TRACKS.md 索引 token、tr-battle 前沿行、对局台账零触碰（DotA 面进度
  载体是 DOTA_STATUS.md）。

## 证据 ID（查库先行，零新取证零 REA job）

- **E-0211 增补P**（M② 注册族 21 全表＋M⑤ 计数字段）＝main 后登记面承载
  （`TriggerEventRegistry`）。
- **E-0211 增补Q＋E-0231 事实J/K**＝TimerStart 自订阅通路（handler 直执行）与
  TriggerRegisterTimerEvent 订阅通路（分发站→点火→动作环）两通路逐项计数。
- **E-0318 Q5 沿留**（IsUnitInRegion 区域命中核 0x6f0427f0 未展开；DOTA-BUY-W
  同源登记）＝窗口条件拒第一类。
- **e0269f 沿留**（IsUnitType 虚调/走查族臂体在档未集成）＝窗口条件拒第二类。
- **eps 钳（E-0250 步进核 1e-4f；TIMER-W3/W4 软减核重臂链）**＝周期缺陷读数的
  位形来源（机制候选注记，非修复）。

## 资源/REA 依赖

零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
测试输入＝安装根 Game.dll+四 MPQ＋DotA 样本（套件语料门＋SHA-256 身份门）；
脚本侧依据＝`scripts\war3map.j` 机械解析（调用站计数/函数体行检索/行号钉值），
解析工作件与日志在 `.local/dota-trig-w/`（scan_timers.py/.out.txt、probe_run*.log、
回归日志），不入仓。

## 实现范围

- 新套件 `crates/war3/tests/dota_trig_callbacks_e0211.rs`，5 测，零产品改动：
  1. `dota_main_registers_trigger_and_timer_faces`——main 后登记面逐项：注册 1123 条
     （九族分组精确钉：PlayerUnitEvent 930/UnitEvent 77/PlayerChat 24/EnterRegion
     23/TimerEvent 35/TimerExpireEvent 12/PlayerEvent 10/UnitInRange 6/
     GameStateEvent 6，和=1123）、有登记触发器 170；timer 对象 49、已启动 3、
     handler 分布（MXI/MarkGameStarted 各 1）；脚本侧对照＝全位置站数 797/34
     （`dota_tick_e0231` 同口径机械解析）。
  2. `dota_timer_path_single_shot_handlers`——TimerStart 通路逐项：窗口（0.39s）内
     恰 2 对象到期；MarkGameStarted 单发 1 次且 handler 真执行（进入字恰 1 次）；
     99999s 占位定时器 handler 缺席零执行；bj_stockUpdateTimer（MXI，初始延迟
     ≫窗口）不到期。
  3. `dota_timer_event_period_divergence_is_pinned`——**缺陷读数钉**：S1I（脚本
     注册 `TriggerRegisterTimerEvent(t,15,true)`，main 直达站）与 G7O（注册 1s）
     在 0.39s 窗口内各到期 6501 次；per-trigger 到期 due 差分中位＝软减链收敛的
     eps 位形 ~9.998679e-5（窄区间位级钉）。机制候选（注记非修复）：TimerEvent
     周期位重臂的 duration 未承载注册 timeout（读 0→soft_sub 链收敛后步进核
     eps=1e-4f 钳）——周期域写方未取证，取证闭合落修复后本测改钉。
  4. `dota_window_condition_and_action_volumes`——窗口量面：条件求值 16,698,472 次、
     动作执行 16,002,505 条（周期缺陷放大的确定性读数）；头部热点 N1I 过滤条件
     16,215,848 次、C9O 动作 15,996,000 条；条件函数内结构化拒逐类（叶计 0 不
     传播）：IsUnitInRegion 与 IsUnitType 各 ≥1 次、恰两类（E-0318 Q5/e0269f
     沿留——开局窗口即触发的样本面）。
  5. `dota_window_creates_neutral_hostile_units`——开局状态变化：活性单位 122→592，
     新增 470 个全部归属玩家 12（中立敌对；脚本侧对拍 L92700 `set DO=Player(12)`
     绑定站），36 类型含野怪样本（nkob/ngns/ncen/nsat/nogm；nkob 创建站
     `CreateUnit(DO,1852534626,…)`＝fourCC 整数机械对拍）。
- 读数供给沿 `dota_lane` 台架显式输入纪律（开门三站注入、族 +0x48=帧 ts 算术秒、
  固定步 25ms、窗口=门关 3 帧+门开 24 帧——同 `dota_tick_e0231`）。

## 读数（三跑逐项相同；严格语料门）

| 项 | 读数 |
| --- | --- |
| main 后登记 | 1123 条/170 触发器（九族分组见上） |
| main 后 timer | 49 对象/3 已启动；MXI、MarkGameStarted、1 个映射外 handler |
| Timer 通路窗口 | 2 到期（MarkGameStarted 单发真执行 1 次；99999s 占位零执行） |
| 触发器通路窗口 | 73,066 次到期（DOTA-TICK 通路读数同值） |
| S1I/G7O 周期 | 各 6501 次/窗口；per-trigger 差分中位 ~9.998679e-5 |
| 窗口量 | 条件 16,698,472 次／动作 16,002,505 条；N1I 16,215,848／C9O 15,996,000 |
| 条件拒 | IsUnitInRegion＋IsUnitType 恰两类，均 ≥1 次 |
| 活性单位 | 122→592；新增 470 全 owner=12；36 类型含野怪五样本 |

## 未决项（登记不猜测）

1. **TimerEvent 周期承载缺陷**（测试 3 钉）：重臂 duration 读 0 的写方未取证——
   注册臂 timeout→节点周期域的转录与修复归定时器域窗；修复后测试 3 改钉。
2. **条件内 native 缺口**（测试 4 钉样本面）：IsUnitInRegion＝E-0318 Q5 沿留
   （BUY-W 已登记落码位）；IsUnitType 走查族臂＝e0269f 体级转录在档未集成。
   两者在条件函数内被叶求值计 0（不传播），其语义影响（被拒条件的轮询分支
   是否因此走错支）未核。
3. **新增单位身份只钉类型集与归属**：36 类型的逐类坐标/朝向/正确性未核
   （负坐标钳缺口 A 与朝向缺口 B 沿 TAVERN 窗登记）。
4. **登记面 1123 条是实跑数**：脚本侧静态站数（含 blizzard.j 注册面）只作存在性
   对照不作等值断言（循环展开多对一）；blizzard.j 侧站数未单扫。
5. 窗口仍只有 0.39s 游戏时间；更长走时的回调行为、开局 HUD 显隐、玩家输入面
   均未动。

## 验证结果

- `cargo test -p war3 --test dota_trig_callbacks_e0211`：**5 passed／0 failed／
  0 ignored**（122.93s；调试构建＋语料门；TMP 重定向 `.local/dota-trig-w/tmp`——
  %TEMP% 根 code 5 环境红沿既有配方规避）。三轮读数逐项相同（第一/二轮 4 过 1 败
  为本窗断言口径自纠：全局 due 差分中位含同帧 0、应钉 per-trigger 差分；eps 位形
  9.998679e-5 非 1e-4 整——软减链收敛位形，侦察打印 `.6` 精度舍入假象勘正）。
- 同域回归（定向十套件，多窗口令；`WAR3_REQUIRE_DOTA_CORPUS=1`，EXIT=0 全绿）：
  dota_trig_callbacks_e0211 5／dota_tick_e0231 1／game_client_dota_entry_e0211 1／
  trigger_events_e0211 11／tick_runtime_e0231 33／world_entry_script_e0231 10／
  dota_tavern_world_e0323 3 过 2 忽略／dota_initial_selection_e0328 3 过 1 忽略／
  dota_tavern_select_e0328 3 过 1 忽略／dota_buy_hero_e0328 6 过 2 忽略——全部
  0 failed（忽略项均为既有验收位，与 TAVERN/BUY 窗登记一致）。
- `cargo check -p war3 --test dota_trig_callbacks_e0211`：Finished，EXIT=0，零警告。
- `cargo check -p war3 --test dota_trig_callbacks_e0211`：Finished，EXIT=0，零警告。
- rustfmt `--edition 2021` 单文件通过；文件纯 LF。
- 全量未跑（多窗口令）。

## 账目

- `crates/war3/tests/dota_trig_callbacks_e0211.rs`（新）。
- `docs/DOTA_STATUS.md`：§2「JASS 虚拟机、触发器、计时器」行改「部分接通」并补
  逐项读数与周期缺陷登记；§8 加核对记录（本记录指针）。
- `docs/evidence/e0211.md`：尾部消费注记（登记面/两通路逐项/条件拒样本面）。
- 本记录。
- 工作件（scan_timers.py、war3map.j 副本、侦察件两轮日志、回归日志）在
  `.local/dota-trig-w/`，不入仓；盘面临时侦察件 `crates/war3/tests/
  dota_trigw_probe_tmp.rs` 收尾删除（未提交）。
- EVIDENCE.md/TRACKS.md 索引 token、tr-battle 前沿行、对局台账零触碰；他窗在途件
  （BUY-W 六件、Codex M 面）零触碰零卷入。
