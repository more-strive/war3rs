# STOPMAP-W：对局线「停点盘点」——melee 脚本从启动到停下的每个停点机械收表（只测窗）

- 日期：2026-12-03 夜开工 → 2026-12-04 收班；轨道：对局线（TR-BATTLE）；任务书＝`.zcode/plans/parallel-development-prompts-20261203.md`「STOPMAP-W」节
- 性质：只测不改（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零 `crates/war3/src/` 改动、不碰 `melee_parity_*` 既有断言）；发现实现错误只登记（「实现错误登记」节）
- 开工基线 `991deb55`（GREEN-W 收班提交）；**正式读数基线＝HEAD `ec92a2b0`**（窗口内主目录两次前进：`dbbf6c89`〔含 AI-DRIVE-W `cd3edf96`〕→`ec92a2b0`〔RNG-SWAP-W〕——见「读数与提交绑定」）
- 目标二进制哈希核对（开工 sha256sum，一致）：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
- 他窗在途（不碰）：LAN 子屏消费窗（`menuflow/*`、`glue/*`、`tests/menu_lan_subscreen_e0331.rs`）、AIDRIVE-EV（`docs/evidence/e0330.md` 增补在途——闭合 R82 证据空洞 G1–G11）、REMAIN7-EV（台账 R84 节在工作树在途）；RNG-SWAP-W 已于窗口内落地（`ec92a2b0`，台账 R85）

## 目标

沿 `crates/war3/tests/melee_parity_e2e_b8.rs` 的正式入口，把一局 melee 脚本从启动到停下出现的每个停点
（native／命令／Pending／Unsupported／结构化拒）从 journal 机械收成表：native 名／地址锚／拒因／首现帧与玩家
／调用栈可得则附；按首次出现帧排序，每行归三类之一（已有证据可落码／证据空洞〔需取证，列地址〕／
产品侧未接线〔证据在库，缺消费窗〕），作为后续派刀输入。帧窗延到数分钟（25ms/帧），长跑用例环境变量门控。

## 证据 ID 与资源/REA 依赖（全是消费，零新增）

- `docs/evidence/e0269.md`：§1 点火链／§4 消费桥／§8 真闭包／§9 消费契约与剩余阻塞——B8 入口推进史的依据。
- `docs/evidence/e0278.md`：面⑥（StartMeleeAI 初分）等 melee 闭包残 25 名体级。
- `docs/evidence/e0330.md`：Q1.2（`CAiPlayer::StartScript@0x6f8a0b00`：读档链取 {common.j, common.ai, 脚本}→编译→
  独立 VM→`StartThread(0)`）、Q2.3（`CAiThread::Run@0x6f890960` op_limit 300,000／返 2→1.0s 定时器 `0xd01bf`／
  `OnTimer@0x6f8924a0` 暂停门）；消费注记（R82 AI-DRIVE-W：证据空洞 G1–G11 登记）。
- `docs/evidence/e0328.md`：六族 153 名（归类时的证据指针）。
- `docs/evidence/e0211.md` 增补K⑥ 定谳（`FUN_6f7ebc30` 赋值矩阵 `real←{4 插转换,5}`、NodeCall 检查体
  `FUN_6f7eb970` 的 int 形参∧real 实参插 `NodeCast`）与增补V 未决④（`GetPlayerController` 对象初值未证）——
  「实现错误登记」①②的依据。
- `docs/evidence/e0130.md`（MPQ 生效覆盖序）——AI 三文件单元供给序的归类备注指针。
- 桥级台账口径＝`crates/war3/tests/native_coverage_audit_e0211.rs`（`common/native_ledger.rs` 五类：
  ArmedOk／ArmedReject／TableUnsupported／NotInTable／Panic）；表内「桥级分类」列由它逐名机械取样。
- 语料：`testdata/WarcraftIIIFrozenThrone`（本机 1.27）；`war3.mpq:(2)BootyBay.w3m`、`War3x.mpq:(4)LostTemple.w3m`
  （B8 双图同源）；三文件哈希见停点表「语料闭包事实」。
- REA：零 job、零 raw、零 summary。

## 读数与提交绑定（隔离树；重基史）

- 开工当晚主目录有他窗在途改动（`crates/war3/src` 多处），本窗读数一律取自隔离树
  `.local/melee-stopmap-20261203/tree/`（`git archive` 导出＋独立 `target/`；`testdata` 以 Junction 指主目录安装源，
  只读不动）。
- **重基一**：首版读数在 `991deb55` 上取。2026-12-04 复核发现主目录 HEAD 已到 `dbbf6c89`，其间 `cd3edf96`
  （AI-DRIVE-W，对局台账 R82）落地——正是任务书点名停点的接线方，停点成因必然改变。处置：隔离树按
  `git diff --name-only 991deb55 HEAD` 覆盖到 `dbbf6c89`（变动文件面＝`world_runtime/ai/{drive,mod,player}.rs`、
  `script_runtime/{tick_exec.rs,ai_natives/{entry,mod}.rs}`、`world_runtime.rs`、`battle_ai_drive_*` 测试），测试补
  ai-drive 注记源后重测。
- **重基二**：收班期间 RNG-SWAP-W 落地（`ec92a2b0`，对局台账 R85；`crates/war3/src` 7 个文件＋4 个测试文件），
  提交基随之移动。处置：隔离树再按 `git diff --name-only dbbf6c89 ec92a2b0 -- crates` 覆盖到 `ec92a2b0`，
  归类侧表与实现错误登记的文件行号按该提交重核（`tick_exec.rs` 的随机核 native 臂区改写，第 3023 行之后整体
  后移 8 行；其余被引文件未动），全套（短窗＋24000 帧长跑＋双跑＋重数＋`cargo check --workspace --all-targets`）在该提交的
  干净源码上重跑。
- **下文一切读数以 `ec92a2b0` 为准**；`dbbf6c89` 上的同套读数与它停点哈希逐跑相同（见「验证结果」；读数
  摘抄留存 `.local/melee-stopmap-20261203/out-dbbf6c89-readings.txt`）。`991deb55` 读数只留作「AI-DRIVE-W 落地前」
  参照（留存 `.local/melee-stopmap-20261203/out-991deb55/`，由六源版生成器产出——现行七源重数脚本不适用于该
  目录，当时以六源版重数核过 ALL OK）。
- 教训（入项目记忆）：盘点类读数必须绑定提交；被测面的接线方一落地，同一入口的停点成因就变。

## 正式入口复刻与场景

- `stopmap/lane.rs` 逐站复刻 B8 `b8_open`：EffectiveStore→三文件编译→`WorldEntryChain` 脚本车道→`<init>`→config
  （先行重跑的 `<init>` 链结局逐条留）→会话域显式注入→`begin_world`→main→开跑站三站（`net_join`／
  `net_event_state3`／`net_event_playing`）→25ms 帧循环。`stopmap_entry_matches_b8_formal_entry` 以 36 条入口锚
  （`ENTRY_ANCHORS`）逐条对上 B8 源，防两处入口漂移。帧号约定：编译 -6／`<init>` -5／config -4／世界启动 -3／
  main -2／开跑站 -1，正帧＝世界帧。
- 场景：`base`＝B8 原注入原样；`comp`＝追加 `players_state[1].controller=MAP_CONTROL_COMPUTER`。为什么要有
  `comp`：B8 入口不注入电脑控制者，`MeleeStartingAI` 的 `GetPlayerController(p)==MAP_CONTROL_COMPUTER` 门不命中，
  `PickMeleeAI→StartMeleeAI` 不被调用（语料闭包事实：`MeleeStartingAI` 调用位 1 处＝地图 `war3map.j`
  `Trig_Melee_Initialization_Actions`，`StartMeleeAI` 调用位 4 处＝`blizzard.j` `PickMeleeAI`）——任务书点名的
  「StartMeleeAI 之后」只有电脑玩家在场上才走得到。注入落在 `players_state` 记录而不是 `session_controllers`：
  `GetPlayerController` 读序是 `players_state` 记录优先，而 B8 原注入下该记录已由 config 期别的写方
  `or_default()` 建出（`controller` 缺省 0——见实现错误登记②），后注入的会话面会被遮住。
- 2 图 × 2 场景＝4 跑。

## 停点源全集与规则（闭包锁）

一张跑内可达的全部观测面，缺一面停点就会静默漏出表：

| 源 | 落盘 | 选行规则 |
|---|---|---|
| 触发器事件 journal | `journal_trigger.tsv` | T-NOTFOUND／T-ERR／T-EXIT／T-REJ／T-EVAL |
| 世界钟例程 journal | `journal_tick.tsv` | K-DEPLETED／K-GATE／K-TIMERGATE／K-CONFLICT／K-OBSERVER／K-SAVEARM |
| 单位命令审计 | `journal_unit_orders.tsv` | U-INTAKE／U-CANTPATH／U-ZEROSPEED／U-GAVEUP |
| 记录流站路由 | `journal_routes.tsv` | R-ROUTE |
| 记录流分发事件 | `journal_events.tsv` | E-EVENT |
| 带戳输入 | `journal_stamps.tsv` | I-STAMP |
| AI 线程驱动注记（审计读数，不入触发器 journal） | `journal_drive.tsv` | D-NOTE（六变体全记） |
| 编译期界外／引导站／〈init〉链／命令泵 | `pre_run.tsv` | C-OUTER／B-WORLD／B-GATE／T-INIT／P-PUMPERR |
| AI 玩家逐帧状态采样 | `ai_signatures.tsv` | A-UNDRIVEN（已登记未推进） |
| 三文件调用位计数 | `corpus_facts.txt` | C-NOLAUNCH（melee 图不出行） |

- 完整规则表（逐变体的类别映射）＝`stopmap/select.rs` 模块头。类别（native／命令／Pending／Unsupported／
  结构化拒）由规则机械给：VM 出口码 2→Pending、5→native、6／7→结构化拒、其余→Unsupported。
- **编译期闭环锁**：选行 `match` 对产品枚举逐变体穷尽、不用通配（TriggerJournalOp 23／DispatchOutcome 6／
  JournalOp 23／MotionChainRow 15／OrderIntake 3／ChainRouteOutcome 7／ChainEventOutcome 3／
  StampDisposition 7／DriveNote 6）——产品新增 journal 变体时本套件编译红。
- 编译期「native 形参声明」记录（`native X takes …`，两图各 1002 条）是声明式记录、不产生发射，**非停点**
  （`pre_run.tsv` 里 `is_stop=0`，只在 `meta.txt` 计数）；其余界外构造才是停点（实测 0 条）。
- VM 无调用栈设施（`VmError` 不带实参／pc，`VmExit` 只有 code／return_value／dispatched）⇒「调用栈」列只能给
  journal 包裹层（宿主按名运行／动作环／timer handler／ForGroup 成员）＋进入字；「玩家」列只在 journal 载有
  玩家／槽号处可填。

## 实测结论（HEAD `ec92a2b0`）

- **base 场景两图：0 停点行**（200 帧与 24000 帧同）。五类在全部 journal 里零命中；引导读数全绿
  （main 出口码 1、编译期界外 0 条、〈init〉链 1 个函数完成、命令泵错误 0）。
- **comp 场景两图：2 停点行**，同在帧 -2（boot:main），24000 帧内无新增：
  - #1 `D-NOTE` Pending `AiScriptUnitSource`（`ScriptSourceUnavailable { slot: 1 }`）——**因**；
  - #2 `A-UNDRIVEN` Pending `StartMeleeAI`——**果**：AI 线程自 boot:main 到帧末 `runs=0`／`ops_used=0`
    （`ai_state_runs=1:1段[boot:main..frame:23999]`，末态签名见跑清单）。
- 任务书点名「StartMeleeAI 之后 AI 线程零调用方」＝**实测成立，但形态随提交变了**：
  - `991deb55`（参照）：驱动整体缺席，只见 `A-UNDRIVEN` 一行；
  - `dbbf6c89` 起（`ec92a2b0` 同）：`StartMeleeAI` 桥臂登记启动请求→`start_script` 挂线程 0→宿主 run 尾／帧泵尾
    `drive_ai_threads()` 取到待首跑线程，但 B8 入口没装三文件单元供给面（`AiScriptUnitSource::set_source`
    全库零生产调用方）→记 `ScriptSourceUnavailable`、线程不执行。
- 归类分布：产品侧未接线 2／已有证据可落码 0／证据空洞 0／待归类 0。
- **「零 native／命令类停点」不等于已对齐**，三处要一起读：
  1. 读数异常面（非停点，机械判据）记 4 键——journal 实数字段的位型是小整数：`Family1Armed.due`=120（boot:main）、
     `TimerFire.due`=120（帧 0）、`GroupEnumCollected.radius`=1500 与 2000（各 boot:main）。成因＝整数字面量赋给
     `real` 未做位型转换，这是实现错误，见登记①；
  2. 单位命令／站路由／分发事件／带戳输入四源 journal 全程 0 条——本入口不发单位命令，这几族规则在实跑里
     无条目可选，只有合成条目自检覆盖（`stopmap::synthetic`）；
  3. 产品自述的静态登记面 14 行结构性 Pending／Unsupported 不随帧窗出现（源侧订阅体未证、世界模拟本体等），
     随表落盘备查。

## 停点表（机械嵌入；生成器＝`crates/war3/tests/melee_stopmap_e0269.rs`）

<!-- STOPMAP:TABLE:BEGIN 机械嵌入（splice_stopmap.py 自 out/{short,long}/stopmap.md 拼接；勿手改） -->
生成器＝`crates/war3/tests/melee_stopmap_e0269.rs`（规则表＝`stopmap/select.rs` 模块头；归类侧表＝`stopmap/classify.rs`）。完整产物（各跑分表、逐条 journal TSV、复跑块）在落盘目录 `.local/stopmap-g12-rewire-20261204/out/<用例>/<跑>/`；下文只嵌合并表与对账面。——本表＝STOPMAP-G12-W 重嵌（2026-12-04，测试车道接入 G12 AI 供给面后的当前表；读数基线＝隔离树 HEAD `b9335194`〔含 R90 AI 续跑＋R91 real←int〕＋本窗接线 `80c935e4`；上方 R87 正文读数＝该窗当时基线〔供给面未装〕的历史记录）。

### 短窗 200 帧（默认门）
#### 跑清单

| 跑 | 场景 | 地图（档:内路径） | 电脑控制者注入 | 帧数 | 游戏时 ms | 世界单位 | 墙钟 ms | journal 条数 trig/tick/orders/routes/events/stamps/drive | 停点行（按规则） | 读数异常行 | AI 末态签名（玩家槽→签名；空＝无 AI 玩家） | 引导停点 | AI 供给面（G12）／驱动步进 | 引导读数（main 出口码／编译期界外／〈init〉链／命令泵错误／命令链步数） |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| booty_base | base | war3.mpq:(2)BootyBay.w3m | none | 200 | 3000 | 71 | 188 | trigger=672 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=0 | 0（） | 0 |  | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；none（无 AI 单元请求）；steps=0 op_limit=0 suspended=0 sync_wait=0 idle() resumed() first=- | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |
| booty_comp | comp | war3.mpq:(2)BootyBay.w3m | players_state[1].controller=1（MAP_CONTROL_COMPUTER） | 200 | 3000 | 71 | 275 | trigger=683 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=16 | 16（D-NOTE=16） | 0 | 1:sc=true/flags=0x687fb8/vm=1/threads=5[0:0:true:100:0:2:3,1:23798:true:3:0:3:3,2:19946:true:2:0:3:3,3:20856:true:1:0:5:3,4:12072:true:2:0:3:3]/cmds=0/cur_thread=-1/pause_count=0/towns=0/harvest=1/script=orc.ai | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；orc.ai: common.j=War3Patch.mpq:166690 common.ai=War3Patch.mpq:98429 scripts\orc.ai=War3x.mpq:23228 words=23980 symbols=1486 unsupported=1081；steps=16 op_limit=0 suspended=5 sync_wait=0 idle() resumed(11x code3) first=boot:main(code=3) | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |
| lt_base | base | War3x.mpq:(4)LostTemple.w3m | none | 200 | 3000 | 121 | 443 | trigger=728 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=0 | 0（） | 0 |  | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；none（无 AI 单元请求）；steps=0 op_limit=0 suspended=0 sync_wait=0 idle() resumed() first=- | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |
| lt_comp | comp | War3x.mpq:(4)LostTemple.w3m | players_state[1].controller=1（MAP_CONTROL_COMPUTER） | 200 | 3000 | 121 | 292 | trigger=739 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=16 | 16（D-NOTE=16） | 0 | 1:sc=true/flags=0x687fb8/vm=1/threads=5[0:0:true:100:0:2:3,1:23798:true:3:0:3:3,2:19946:true:2:0:3:3,3:20856:true:1:0:5:3,4:12072:true:2:0:3:3]/cmds=0/cur_thread=-1/pause_count=0/towns=0/harvest=1/script=orc.ai | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；orc.ai: common.j=War3Patch.mpq:166690 common.ai=War3Patch.mpq:98429 scripts\orc.ai=War3x.mpq:23228 words=23980 symbols=1486 unsupported=1081；steps=16 op_limit=0 suspended=5 sync_wait=0 idle() resumed(11x code3) first=boot:main(code=3) | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |


#### 跨跑合并停点表（按首现帧序；同键聚合）

| # | 首现帧 | 阶段 | 跑 | 源 | 规则 | 类别 | 名 | 地址锚 | 拒因 | 玩家 | 包裹层 | 次数 | 末次帧 | 首现定位 | 桥级分类 | 归类 | 证据指针／备注 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | -2 | boot:main | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=0.1 秒排；线程 0 | 1 | AiThreadDrive::notes | 2 | -2 | ai-drive#0 |  | 待归类 |  |
| 2 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 0 | 1 | AiThreadDrive::notes | 2 | 3 | ai-drive#1 |  | 待归类 |  |
| 3 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=3 秒排；线程 1 | 1 | AiThreadDrive::notes | 2 | 3 | ai-drive#2 |  | 待归类 |  |
| 4 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=2 秒排；线程 2 | 1 | AiThreadDrive::notes | 2 | 3 | ai-drive#3 |  | 待归类 |  |
| 5 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=1 秒排；线程 3 | 1 | AiThreadDrive::notes | 2 | 3 | ai-drive#4 |  | 待归类 |  |
| 6 | 3 | frame:3 | booty_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=2 秒排；线程 4 | 1 | AiThreadDrive::notes | 1 | 3 | ai-drive#5 |  | 待归类 |  |
| 7 | 3 | frame:3 | lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=1 秒排；线程 4 | 1 | AiThreadDrive::notes | 1 | 3 | ai-drive#5 |  | 待归类 |  |
| 8 | 43 | frame:43 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 3 | 1 | AiThreadDrive::notes | 8 | 163 | ai-drive#6 |  | 待归类 |  |
| 9 | 43 | frame:43 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 4 | 1 | AiThreadDrive::notes | 4 | 163 | ai-drive#8 |  | 待归类 |  |
| 10 | 83 | frame:83 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 2 | 1 | AiThreadDrive::notes | 4 | 163 | ai-drive#7 |  | 待归类 |  |
| 11 | 123 | frame:123 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 1 | 1 | AiThreadDrive::notes | 4 | 163 | ai-drive#10 |  | 待归类 |  |


#### 行数对账（落盘后回读核验；测试断言，不符即红）

| 跑 | 停点行 | Σ聚合次数 | stops.tsv 数据行 | 七源 journal is_stop=1 行＋pre_run is_stop=1 行＋AI 快照行＋语料闭包行 | kinds.tsv 各源和＝journal 总数（trig/tick/orders/routes/events/stamps/drive） |
|---|---|---|---|---|---|---|
| booty_base | 0 | 0 | 0 | 0+0+0+0 | trigger=672 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=0 |
| booty_comp | 16 | 16 | 16 | 16+0+0+0 | trigger=683 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=16 |
| lt_base | 0 | 0 | 0 | 0+0+0+0 | trigger=728 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=0 |
| lt_comp | 16 | 16 | 16 | 16+0+0+0 | trigger=739 tick=4301 unit_orders=0 routes=0 events=0 stamps=0 drive=16 |


### 长跑 24000 帧（环境变量门控）
#### 跑清单

| 跑 | 场景 | 地图（档:内路径） | 电脑控制者注入 | 帧数 | 游戏时 ms | 世界单位 | 墙钟 ms | journal 条数 trig/tick/orders/routes/events/stamps/drive | 停点行（按规则） | 读数异常行 | AI 末态签名（玩家槽→签名；空＝无 AI 玩家） | 引导停点 | AI 供给面（G12）／驱动步进 | 引导读数（main 出口码／编译期界外／〈init〉链／命令泵错误／命令链步数） |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| booty_base | base | war3.mpq:(2)BootyBay.w3m | none | 24000 | 360000 | 71 | 15870 | trigger=72107 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=0 | 0（） | 0 |  | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；none（无 AI 单元请求）；steps=0 op_limit=0 suspended=0 sync_wait=0 idle() resumed() first=- | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |
| booty_comp | comp | war3.mpq:(2)BootyBay.w3m | players_state[1].controller=1（MAP_CONTROL_COMPUTER） | 24000 | 360000 | 71 | 16229 | trigger=73610 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=1508 | 1508（D-NOTE=1508） | 0 | 1:sc=true/flags=0x687fb8/vm=1/threads=5[0:0:true:100:0:7:3,1:23798:true:2:0:301:3,2:19946:true:2:0:300:3,3:20856:true:1:0:600:3,4:12072:true:2:0:300:3]/cmds=0/cur_thread=-1/pause_count=0/towns=0/harvest=1/script=orc.ai | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；orc.ai: common.j=War3Patch.mpq:166690 common.ai=War3Patch.mpq:98429 scripts\orc.ai=War3x.mpq:23228 words=23980 symbols=1486 unsupported=1081；steps=1508 op_limit=0 suspended=5 sync_wait=0 idle() resumed(1503x code3) first=boot:main(code=3) | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |
| lt_base | base | War3x.mpq:(4)LostTemple.w3m | none | 24000 | 360000 | 121 | 15869 | trigger=72163 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=0 | 0（） | 0 |  | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；none（无 AI 单元请求）；steps=0 op_limit=0 suspended=0 sync_wait=0 idle() resumed() first=- | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |
| lt_comp | comp | War3x.mpq:(4)LostTemple.w3m | players_state[1].controller=1（MAP_CONTROL_COMPUTER） | 24000 | 360000 | 121 | 15461 | trigger=73667 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=1509 | 1509（D-NOTE=1509） | 0 | 1:sc=true/flags=0x687fb8/vm=1/threads=5[0:0:true:100:0:7:3,1:23798:true:2:0:301:3,2:19946:true:2:0:300:3,3:20856:true:1:0:600:3,4:12072:true:2:0:301:3]/cmds=0/cur_thread=-1/pause_count=0/towns=0/harvest=1/script=orc.ai | none | installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）；orc.ai: common.j=War3Patch.mpq:166690 common.ai=War3Patch.mpq:98429 scripts\orc.ai=War3x.mpq:23228 words=23980 symbols=1486 unsupported=1081；steps=1509 op_limit=0 suspended=5 sync_wait=0 idle() resumed(1504x code3) first=boot:main(code=3) | main_exit=1；compile_unsupported=1002 条（native 形参声明＝声明式记录非停点 1002 条；其余界外 0 条）；init_chain=1 个〈init〉函数（未完成 0）；chain_pump_errors=0；chain_steps=0 |


#### 跨跑合并停点表（按首现帧序；同键聚合）

| # | 首现帧 | 阶段 | 跑 | 源 | 规则 | 类别 | 名 | 地址锚 | 拒因 | 玩家 | 包裹层 | 次数 | 末次帧 | 首现定位 | 桥级分类 | 归类 | 证据指针／备注 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | -2 | boot:main | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=0.1 秒排；线程 0 | 1 | AiThreadDrive::notes | 2 | -2 | ai-drive#0 |  | 待归类 |  |
| 2 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 0 | 1 | AiThreadDrive::notes | 12 | 20003 | ai-drive#1 |  | 待归类 |  |
| 3 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=3 秒排；线程 1 | 1 | AiThreadDrive::notes | 2 | 3 | ai-drive#2 |  | 待归类 |  |
| 4 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=2 秒排；线程 2 | 1 | AiThreadDrive::notes | 2 | 3 | ai-drive#3 |  | 待归类 |  |
| 5 | 3 | frame:3 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=1 秒排；线程 3 | 1 | AiThreadDrive::notes | 2 | 3 | ai-drive#4 |  | 待归类 |  |
| 6 | 3 | frame:3 | booty_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=2 秒排；线程 4 | 1 | AiThreadDrive::notes | 1 | 3 | ai-drive#5 |  | 待归类 |  |
| 7 | 3 | frame:3 | lt_comp | ai-drive | D-NOTE | 已实现 | Run@0x6f890960→ScheduleTimer(&[thread+0x28]) | 0x6f890960 | 返回码 3（Sleep 挂起）→按 [thread+0x28]=1 秒排；线程 4 | 1 | AiThreadDrive::notes | 1 | 3 | ai-drive#5 |  | 待归类 |  |
| 8 | 43 | frame:43 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 3 | 1 | AiThreadDrive::notes | 1198 | 23963 | ai-drive#6 |  | 待归类 |  |
| 9 | 43 | frame:43 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 4 | 1 | AiThreadDrive::notes | 599 | 23963 | ai-drive#8 |  | 待归类 |  |
| 10 | 83 | frame:83 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 2 | 1 | AiThreadDrive::notes | 598 | 23923 | ai-drive#7 |  | 待归类 |  |
| 11 | 123 | frame:123 | booty_comp lt_comp | ai-drive | D-NOTE | 已实现 | 续跑 FUN_6f7f1970 | 0x6f7f1970 | 自保存 pc 续跑，返回码 3；线程 1 | 1 | AiThreadDrive::notes | 600 | 23963 | ai-drive#10 |  | 待归类 |  |


#### 行数对账（落盘后回读核验；测试断言，不符即红）

| 跑 | 停点行 | Σ聚合次数 | stops.tsv 数据行 | 七源 journal is_stop=1 行＋pre_run is_stop=1 行＋AI 快照行＋语料闭包行 | kinds.tsv 各源和＝journal 总数（trig/tick/orders/routes/events/stamps/drive） |
|---|---|---|---|---|---|---|
| booty_base | 0 | 0 | 0 | 0+0+0+0 | trigger=72107 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=0 |
| booty_comp | 1508 | 1508 | 1508 | 1508+0+0+0 | trigger=73610 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=1508 |
| lt_base | 0 | 0 | 0 | 0+0+0+0 | trigger=72163 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=0 |
| lt_comp | 1509 | 1509 | 1509 | 1509+0+0+0 | trigger=73667 tick=516001 unit_orders=0 routes=0 events=0 stamps=0 drive=1509 |


### 与帧窗无关的结构性读数（取长跑产物；短窗同文）
#### 静态登记面：产品自述的 Pending／Unsupported（结构性；`world_events.rs` 三表，非帧事件）

| 表 | 名 | 状态 | 调用链锚（产品自述） | 证据 |
|---|---|---|---|---|
| consumers_for:GAME_TICK(0x40090092) | world-simulation-body | Pending | GameTick handler FUN_6f34d430（9B 桩）→FUN_6f02efc0 门 [管理器+0x38]==0→定时器管理器域四步（6f036e70/6f036fb0/6f036f10/6f037050）→四族 fire 体 FUN_6f0370f0/7140/7190/71e0——**四族结构/最小堆/fire 形状已建模（tick_consumers::TimerDomain，形状级零业务：族1 回调=分发站调用形状、trigger 评估不实现）**；注册面（TimerCreate 带）与族2/3/4 业务身份未开（沿留）——无行为实现红线 | E-0231 事实G+raw u；v..ad 事实J（刀11 形状建模） |
| consumers_for:GAME_TICK(0x40090092) | unit-movement | Pending | 订单下发链+步进执行链已证（E-0250 事实A/H/L/M）：泵 fire（FUN_6f30ada0 宿主+4/+0x10 双槽 vt[+0x10]）→CGroup 消费带（FUN_6f216530/600/3f0）→推入原语（FUN_6f680620/540/6d0）→CAbilityMove 记录（vt 0x6fa34fd8 七槽）→到期批处理（FUN_6f02eef0 三步族→FUN_6f6b6700→FUN_6f773bf0→FUN_6f11fde0/FUN_6f11fba0 施加→FUN_6f10cb20 写位+vt 槽21 通知）；步进尾段/中段/软开方/通知同步未闭合（0xd019c/ε 仅证据锚）；接单审计=world_runtime::unit_orders（tick 仅 Pending，零运动执行）；终边未闭=观察者对象身份（沿留⑪）+重臂周期（R-UC-2）+中段合成边（R-UM-1） | E-0231 未决①；E-0250 主班+增补班（事实A/H/I/J/K/L/M） |
| consumers_for:GAME_TICK(0x40090092) | pathing | Pending | 可走性查询面已证（E-0250 事实D/E/N）：world→格 FUN_6f7231a0（1 格=128.0）/类型→掩码 FUN_6f1e3be0/格项 u32 高字节位面∧低 24 连通域链/查询器 FUN_6f0f5100（点/横纵程/环 8 邻/向型探针四类采样器穷尽消费面）；**寻路主算法体=未见（消费面穷尽级）**——查询模型=pathing::WalkabilityGrid 三态结局；CantPath 事件类锚在档（沿留⑭）；已证链零可走性消费不足以补齐运动算法，执行仍 Pending | E-0231 未决①；E-0250 主班（事实D/E）+增补班（事实N） |
| consumers_for:GAME_TICK(0x40090092) | combat-damage | Unsupported | 无证据（世界模拟本体未开） | E-0231 未决① |
| consumers_for:GAME_TICK(0x40090092) | ai | Unsupported | 无证据（世界模拟本体未开） | E-0231 未决① |
| consumers_for:KEY_SAVE_COMPLETE(0x40090096) | save-flow-observer | Pending | 存档流程消费方未取 | E-0210 事实②（save/录像带在档，消费序未逐段） |
| trigger_sources | TriggerRegisterTimerExpireEvent | Pending | 对象参数族（timer 到期挂接）；订阅体源侧未逐——族1 walker 定谳仅证 TimerEvent 键 0x80204 双通道，本族激发路未证（E-0263 §6 保持） | E-0211 增补P M②（订阅体族 FUN_6f25cXX 未逐体）；增补Q；E-0263 §6 |
| trigger_sources | TriggerRegisterDialogEvent | Pending | 源=对话框 UI 交互（E-0089 对话框域在档——确认弹窗族）；事件发射体未取（E-0263 §6 保持） | E-0089/E-0121；E-0211 增补P M②（源侧未开）；E-0263 §6 |
| trigger_sources | TriggerRegisterDialogButtonEvent | Pending | 源=对话框按钮点击（同上 UI 域）；发射体未取（E-0263 §6 保持） | E-0089；E-0211 增补P M②（源侧未开）；E-0263 §6 |
| trigger_sources | TriggerRegisterGameEvent | Pending | 键=0x80200+枚举（域 {0..=0xa,0x100..=0x104}）；已证发射站两处=FUN_6f266ae0〔发 0x80300=+0x100，世界启动尾段 game+0x3e8 清零伴发〕+FUN_6f266b00→FUN_6f266e10(0x80303,0)〔Save 臂〕——发射→订阅触发器派发的消费链未建模（E-0263 §6 保持） | E-0231 事实A 尾四体/ae 定谳 4/刀10；E-0211 增补P M②；E-0263 §6 |
| trigger_sources | TriggerRegisterPlayerChatEvent | Pending | **近闭（E-0263 §6）**：类实名 CPlayerChatEvent 直读（@0x6f973f38）+vtable 0x6f973ec0 全表+slot3=FUN_6f25edc0 双臂（0x80210=EVENT_PLAYER_CHAT(16) 聊天匹配臂——串读+Ordinal_501/579+匹配体 FUN_6f25d160/FUN_6f050cb0 按 [this+0x4c] 臂选；0x80260 臂=FUN_6f248020 单例门→FUN_6f25ef50 转发）；**唯一空洞=命中派发体 FUN_6f2526c0 未逐**（E-0263 未决②）——零点火面 | E-0263 §2/§6（CPlayerChatEvent 全表直读）；E-0210 事实②；E-0211 增补P M② |
| trigger_sources | TriggerRegisterUnitStateEvent | Unsupported | 源=单位状态变更（单位域零证据——E-0263 §6 未涉保持） | E-0231 未决①；world_events GAME_TICK 表；E-0263 §6 |
| trigger_sources | TriggerRegisterTrackableHitEvent | Unsupported | 源=世界交互（trackable 域零证据——E-0263 §6 未涉保持） | E-0231 未决①；AGENTS 红线（无证据不实现）；E-0263 §6 |
| trigger_sources | TriggerRegisterTrackableTrackEvent | Unsupported | 源=世界交互（trackable 域零证据——E-0263 §6 未涉保持） | E-0231 未决①；AGENTS 红线（无证据不实现）；E-0263 §6 |

共 14 行；全集（含 Closed）见 `static_register.tsv`。


#### 读数异常（机械判据；**非停点**——journal 实数字段位型＝小整数，整数字面量被按位型当实数读）

| # | 首现帧 | 阶段 | 跑 | 字段 | 整数位型 | 首现定位 | 次数 |
|---|---|---|---|---|---|---|---|

共 0 键、0 行（各跑 `anomalies.tsv` 行数之和；`int_bits`＝被按位型当实数读的整数）。


#### 语料闭包事实（`corpus_facts.txt` 同文；机械计数）

```text
== booty（war3.mpq:(2)BootyBay.w3m）==
chain_hash 0x8dca80b4
common.j: 166690 B sha256 9cb04da1c75dd30025d96fec12b4302c2f6a1f1a8c864b66d6cf52c65ecde924
blizzard.j: 451847 B sha256 d290865bd673f8394f4e6fb7b4d6720412fed3a447877523cec9e54e65b8e62c
war3map.j: 21075 B sha256 e040822df5c90880dce47c9a22b6943089f3019e52cc40d3a2c45923b93c7b10
MeleeStartingAI：函数体定义=true；native 声明=false；调用位 1 处：war3map.j:Trig_Melee_Initialization_Actions:452（call MeleeStartingAI(  )）
PickMeleeAI：函数体定义=true；native 声明=false；调用位 4 处：blizzard.j:MeleeStartingAI:8671（call PickMeleeAI(indexPlayer, "human.ai", null, null)）；blizzard.j:MeleeStartingAI:8673（call PickMeleeAI(indexPlayer, "orc.ai", null, null)）；blizzard.j:MeleeStartingAI:8675（call PickMeleeAI(indexPlayer, "undead.ai", null, null)）；blizzard.j:MeleeStartingAI:8678（call PickMeleeAI(indexPlayer, "elf.ai", null, null)）
StartMeleeAI：函数体定义=false；native 声明=true；调用位 4 处：blizzard.j:PickMeleeAI:8636（call StartMeleeAI(num,s1)）；blizzard.j:PickMeleeAI:8649（call StartMeleeAI(num,s1)）；blizzard.j:PickMeleeAI:8651（call StartMeleeAI(num,s2)）；blizzard.j:PickMeleeAI:8653（call StartMeleeAI(num,s3)）
StartCampaignAI：函数体定义=false；native 声明=true；调用位 0 处
三文件内 real 声明＋整数字面量初值：26 条（非零 12 条）
  blizzard.j   constant -:74 bj_MELEE_MINE_SEARCH_RADIUS = 2000
  blizzard.j   constant -:75 bj_MELEE_CLEAR_UNITS_RADIUS = 1500
  blizzard.j   constant -:85 bj_STOCK_RESTOCK_INITIAL_DELAY = 120
  blizzard.j   constant -:86 bj_STOCK_RESTOCK_INTERVAL = 30
  blizzard.j   constant -:138 bj_SMARTPAN_TRESHOLD_PAN = 500
  blizzard.j   constant -:139 bj_SMARTPAN_TRESHOLD_SNAP = 3500
  blizzard.j   global   -:529 bj_cineFadeContinueRed = 0
  blizzard.j   global   -:530 bj_cineFadeContinueGreen = 0
  blizzard.j   global   -:531 bj_cineFadeContinueBlue = 0
  blizzard.j   global   -:532 bj_cineFadeContinueTrans = 0
  blizzard.j   global   -:533 bj_cineFadeContinueDuration = 0
  blizzard.j   global   -:558 bj_randomSubGroupChance = 0
  blizzard.j   global   -:571 bj_enumDestructableRadius = 0
  blizzard.j   global   -:611 bj_lastTransmissionDuration = 0
  blizzard.j   local    GetCurrentCameraSetup:1279 duration = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1507 minX = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1508 minY = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1509 maxX = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1510 maxY = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1511 scale = 0
  blizzard.j   local    NearbyElevatorExists:4114 findThreshold = 32
  blizzard.j   local    ChangeElevatorWallBlocker:4138 findThreshold = 32
  blizzard.j   local    ChangeElevatorWalls:4190 distToBlocker = 192
  blizzard.j   local    ChangeElevatorWalls:4191 distToNeighbor = 256
  blizzard.j   local    UnitDropItem:10187 radius = 32
  blizzard.j   local    WidgetDropItem:10214 radius = 32

== lt（War3x.mpq:(4)LostTemple.w3m）==
chain_hash 0x63a3963d
common.j: 166690 B sha256 9cb04da1c75dd30025d96fec12b4302c2f6a1f1a8c864b66d6cf52c65ecde924
blizzard.j: 451847 B sha256 d290865bd673f8394f4e6fb7b4d6720412fed3a447877523cec9e54e65b8e62c
war3map.j: 64244 B sha256 b7b9c69fc3b94361dab526967d25ee3145a81f5b530a63ae4a0996580b9490a5
MeleeStartingAI：函数体定义=true；native 声明=false；调用位 1 处：war3map.j:Trig_Melee_Initialization_Actions:1624（call MeleeStartingAI(  )）
PickMeleeAI：函数体定义=true；native 声明=false；调用位 4 处：blizzard.j:MeleeStartingAI:8671（call PickMeleeAI(indexPlayer, "human.ai", null, null)）；blizzard.j:MeleeStartingAI:8673（call PickMeleeAI(indexPlayer, "orc.ai", null, null)）；blizzard.j:MeleeStartingAI:8675（call PickMeleeAI(indexPlayer, "undead.ai", null, null)）；blizzard.j:MeleeStartingAI:8678（call PickMeleeAI(indexPlayer, "elf.ai", null, null)）
StartMeleeAI：函数体定义=false；native 声明=true；调用位 4 处：blizzard.j:PickMeleeAI:8636（call StartMeleeAI(num,s1)）；blizzard.j:PickMeleeAI:8649（call StartMeleeAI(num,s1)）；blizzard.j:PickMeleeAI:8651（call StartMeleeAI(num,s2)）；blizzard.j:PickMeleeAI:8653（call StartMeleeAI(num,s3)）
StartCampaignAI：函数体定义=false；native 声明=true；调用位 0 处
三文件内 real 声明＋整数字面量初值：26 条（非零 12 条）
  blizzard.j   constant -:74 bj_MELEE_MINE_SEARCH_RADIUS = 2000
  blizzard.j   constant -:75 bj_MELEE_CLEAR_UNITS_RADIUS = 1500
  blizzard.j   constant -:85 bj_STOCK_RESTOCK_INITIAL_DELAY = 120
  blizzard.j   constant -:86 bj_STOCK_RESTOCK_INTERVAL = 30
  blizzard.j   constant -:138 bj_SMARTPAN_TRESHOLD_PAN = 500
  blizzard.j   constant -:139 bj_SMARTPAN_TRESHOLD_SNAP = 3500
  blizzard.j   global   -:529 bj_cineFadeContinueRed = 0
  blizzard.j   global   -:530 bj_cineFadeContinueGreen = 0
  blizzard.j   global   -:531 bj_cineFadeContinueBlue = 0
  blizzard.j   global   -:532 bj_cineFadeContinueTrans = 0
  blizzard.j   global   -:533 bj_cineFadeContinueDuration = 0
  blizzard.j   global   -:558 bj_randomSubGroupChance = 0
  blizzard.j   global   -:571 bj_enumDestructableRadius = 0
  blizzard.j   global   -:611 bj_lastTransmissionDuration = 0
  blizzard.j   local    GetCurrentCameraSetup:1279 duration = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1507 minX = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1508 minY = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1509 maxX = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1510 maxY = 0
  blizzard.j   local    AdjustCameraBoundsBJ:1511 scale = 0
  blizzard.j   local    NearbyElevatorExists:4114 findThreshold = 32
  blizzard.j   local    ChangeElevatorWallBlocker:4138 findThreshold = 32
  blizzard.j   local    ChangeElevatorWalls:4190 distToBlocker = 192
  blizzard.j   local    ChangeElevatorWalls:4191 distToNeighbor = 256
  blizzard.j   local    UnitDropItem:10187 radius = 32
  blizzard.j   local    WidgetDropItem:10214 radius = 32

```


<!-- STOPMAP:TABLE:END -->

验证日志与哈希（同机械嵌入）：

<!-- STOPMAP:RUNLOG:BEGIN 机械嵌入（同上；勿手改） -->
```text
# 短窗日志 run_short_b2.log
running 4 tests
test stopmap_long_run ... ok
test stopmap_entry_matches_b8_formal_entry ... ok
test stopmap::synthetic::stopmap_rules_on_synthetic_entries ... ok
test stopmap_short_window ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s
short exit=0
# 长跑日志 run_long_b2.log
running 1 test
[booty_base] 双跑确定性：stops.tsv 0 行字节全等
[booty_comp] 双跑确定性：stops.tsv 1508 行字节全等
[lt_base] 双跑确定性：stops.tsv 0 行字节全等
[lt_comp] 双跑确定性：stops.tsv 1509 行字节全等
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 156.19s
long exit=0
# 独立重数 recount_short.log
== booty_base == OK: no discrepancies
== booty_comp == OK: no discrepancies
== lt_base == OK: no discrepancies
== lt_comp == OK: no discrepancies
ALL OK
# 独立重数 recount_long.log
== booty_base == OK: no discrepancies
== booty_comp == OK: no discrepancies
== lt_base == OK: no discrepancies
== lt_comp == OK: no discrepancies
ALL OK
# stops.tsv 行数与 sha256（双跑确定性＝long 与 long-again 逐跑同哈希）
short/booty_base rows=0 sha256=521fd39a764915dbe9d8d5c37345d588ba5a45ea37226ef3494dcc481d5cf9e7
short/booty_comp rows=16 sha256=62cf4bbcfb941c959bcf733a2d04ffc18bfceb3ae7b5eda8093b820f4d7d806c
short/lt_base rows=0 sha256=521fd39a764915dbe9d8d5c37345d588ba5a45ea37226ef3494dcc481d5cf9e7
short/lt_comp rows=16 sha256=2752ce65f2457e55cc45cd66c1284bbb16e4176f760436971e68ec24ea35f9db
long/booty_base rows=0 sha256=521fd39a764915dbe9d8d5c37345d588ba5a45ea37226ef3494dcc481d5cf9e7
long/booty_comp rows=1508 sha256=101dd500a8d7d72a38ad5c143e1f89e1cb3a6f542ac2ff9de818d68cd898c3e6
long/lt_base rows=0 sha256=521fd39a764915dbe9d8d5c37345d588ba5a45ea37226ef3494dcc481d5cf9e7
long/lt_comp rows=1509 sha256=e3a800d76b38a2fc7f7200a5b7fa23aba7069457de3e14225ce515c8f400564a
long-again/booty_base rows=0 sha256=521fd39a764915dbe9d8d5c37345d588ba5a45ea37226ef3494dcc481d5cf9e7
long-again/booty_comp rows=1508 sha256=101dd500a8d7d72a38ad5c143e1f89e1cb3a6f542ac2ff9de818d68cd898c3e6
long-again/lt_base rows=0 sha256=521fd39a764915dbe9d8d5c37345d588ba5a45ea37226ef3494dcc481d5cf9e7
long-again/lt_comp rows=1509 sha256=e3a800d76b38a2fc7f7200a5b7fa23aba7069457de3e14225ce515c8f400564a
```
<!-- STOPMAP:RUNLOG:END -->

## 复跑命令与环境变量

门＝环境变量；不设长跑门时默认套件只跑 200 帧短窗。落盘根 `STOPMAP_OUT`（缺省 `<仓根>/.local/stopmap`），
其下按用例分 `short`／`long`／`long-again`（双跑确定性的再跑落独立目录），跑目录＝`<用例>/{booty,lt}_{base,comp}`。

```text
# 短窗四跑（200 帧；默认门）
STOPMAP_OUT=<落盘根> STOPMAP_FULL_FRAMES=3 cargo test --workspace --test melee_stopmap_e0269 stopmap_short_window -- --nocapture
# 长跑四跑＋双跑确定性（帧数门；24000 帧＝600s 游戏时）
STOPMAP_FRAMES=24000 STOPMAP_OUT=<落盘根> STOPMAP_FULL_FRAMES=3 cargo test --workspace --test melee_stopmap_e0269 stopmap_long_run -- --nocapture --test-threads=1
# 只跑一跑（例 booty_comp）
STOPMAP_OUT=<落盘根> STOPMAP_ONLY=booty_comp cargo test --workspace --test melee_stopmap_e0269 stopmap_short_window -- --nocapture
# 入口锚自检／规则合成自检（无语言料）
cargo test --workspace --test melee_stopmap_e0269 stopmap_entry_matches_b8_formal_entry stopmap_rules_on_synthetic_entries
# 独立重数（第二通道；第一通道＝测试内回读核验，断言不符即红）
python -I evidence/parsers/e0269-stopmap-recount.py <落盘根>/short
python -I evidence/parsers/e0269-stopmap-recount.py <落盘根>/long
```

- 任一停点行的定位：表内「首现定位」列＝`<源>#<seq>`，到该跑目录的对应文件找 seq 行（源→文件映射见各跑
  `stopmap.md` 文末「复跑」块）。
- `STOPMAP_FULL_FRAMES`＝世界钟例程 kind 写全明细的首 N 帧（缺省 3；`-1`＝全程——明细行很大，长跑别开）。
- `cargo test` 过滤器写 `stopmap` 可一次跑到全部四项（含长跑门未设时的早退）。

## 派刀输入（按本表）

1. **AI 三文件单元供给面接线**（两行停点共同的因；产品侧未接线）：供给 trait `AiScriptUnitSource` 与消费体
   `AiThreadDrive::drive` 都在库（`cd3edf96`），缺的是宿主在脚本车道入口按 E-0130 生效序把已编译单元装进
   `set_source`（对局台账 R82 G12）。接上后预计顺次出现 `D-NOTE` 的 `CodeRunPending`／返回码处置类显式
   Pending——R82 登记的证据空洞（G1／G2／G3／G6／G7，地址在档），AIDRIVE-EV 窗在途闭合，以其 `e0330.md`
   增补为准。
2. **整数字面量→`real` 转换缺失**（实现错误登记①）：证据在库（E-0211 增补K⑥），属「已有证据可落码」的修正刀；
   影响面由修正刀量化（同值常量：补货初始延迟、清场／找矿半径）。
3. **`GetPlayerController` 读序缺省不一致**（登记②）：E-0211 增补V 未决④；需先裁决对象初值口径。
4. 登记面陈旧文案（登记③）：文案维护，无行为面。

## 实现错误登记（只登记不修；行号＝HEAD `ec92a2b0`）

① **整数字面量赋给 `real` 未做位型转换**（证据在库，行为错）
- 位置：`crates/war3/src/script_runtime/compiler.rs:1013–1017`（`Tok::Int` 一律发 `OP_LITERAL KIND_INTEGER`）；
  局部声明初值 `:1378–1399` 与全局 `<init>` 初值 `:1790–1798`（`declare_global`）都只发 `OP_VAR_WRITE`，
  只实现了 null 矩阵门、没实现整→实转换。
- 依据：E-0211 增补K⑥ 定谳——Set 检查尾 `FUN_6f7ebc30` 赋值矩阵 `real←{4 插转换,5}`（整数 4 赋 real 要插
  转换）；NodeCall 检查体 `FUN_6f7eb970`「int 形参∧real 实参→`FUN_6f7eb3d0` 插 `NodeCast`」（call 语境的另一向）。
- 实测读数（本窗读数异常面，四跑同现）：`Family1Armed.due` 位型＝整数 120（boot:main），同值 `TimerFire.due`
  于帧 0 出现；`GroupEnumCollected.radius` 位型＝整数 1500／2000（boot:main）。语料闭包事实里 `real` 声明配
  整数字面量初值的 26 条（非零 12 条）中，值为 120／1500／2000 的只有 `bj_STOCK_RESTOCK_INITIAL_DELAY`／
  `bj_MELEE_CLEAR_UNITS_RADIUS`／`bj_MELEE_MINE_SEARCH_RADIUS` 三条常量（清单见停点表「语料闭包事实」）——
  数值对应。
- 不追到具体走样程度（例：清场半径读成 2e-42 时枚举到几个单位、计时器当帧触发后的下游）——那是修正刀的
  验收面；本窗只登记「位型未转换」这个读数与证据依据。

② **`PlayerSlotRecord` 的 `controller` 缺省 0 与 `GetPlayerController` 文档缺省 5 不一致**
- 位置：`crates/war3/src/script_runtime/tick_exec.rs:807–815`（`#[derive(Default)]`，`controller: i32` 缺省 0）；
  读臂 `:4188–4200`——`players_state` 记录优先、命中即返回 `r.controller`，文档（`:864–868`／`:4183–4187`）
  写明缺省 5＝`MAP_CONTROL_NONE`。写臂 `:3672–3728` 六个 native（`SetPlayerStartLocation`／`SetPlayerColor`／
  `SetPlayerController`／`SetPlayerRacePreference`／`SetPlayerRaceSelectable`／`SetPlayerTeam`）都经
  `entry(slot).or_default()` 建记录——记录一旦被其中非 controller 的写方建出，`GetPlayerController` 就返回 0
  （＝`MAP_CONTROL_USER`）而不是 5，且遮住 `session_controllers` 注入面。
- 依据：E-0211 增补V 未决④（对象初值／会话写方未证）。本窗 `comp` 场景的注入之所以落 `players_state` 而不是
  `session_controllers`，就是被这个读序遮蔽逼出来的（实测：会话面注入不生效）。
- 待裁决：对象初值取证之前，至少应让「未写过 controller 的记录」回落到文档缺省，或把 derive 缺省改成 5——
  取哪个由属主窗按未决④定；本窗不改。

③ **静态登记面两行陈旧**：`crates/war3/src/world_events.rs:138–149`，GAME_TICK 消费方 `combat-damage`／`ai` 两行
  仍写 `Unsupported`「无证据（世界模拟本体未开）」，而攻击执行域（E-0257）与 AI 脚本域（E-0330）已各自落档。
  源侧表与消费侧表分立（该档 `:243` 注释明示消费侧红线不动），所以状态值可能是有意保留，但「无证据」的
  chain 文案已不成立——登记给登记面属主核改，非行为面。

④ **B8 正式入口不读 `CompileOutput.unsupported`**（观察，无现时后果）：`melee_parity_e2e_b8.rs` 全文无
  `unsupported` 读点，编译期界外构造清单在 B8 入口被丢弃；现测两图均为 0 条（另 1002 条是声明式记录），故无
  后果。本套件的 `pre_run.tsv` 已逐条落盘补上这个观测面。VM 出口码 B8 入口是查的（`<init>`／config／main
  三处 `assert_eq!(…, EXIT_COMPLETED)`），不在本条内。

## 未决项

- AI 供给面接线后的下一批停点未测（依赖派刀输入 1）；其证据空洞以 AIDRIVE-EV 窗增补为准。
- 实现错误①②③④ 待各自属主裁决与修正；本窗零改动。
- 单位命令／站路由／分发事件／带戳输入四族规则只有合成条目自检，没有实跑条目——需要一条「发单位命令」的
  场景才测得到，不在本窗任务书内。
- 长跑墙钟偏慢且未归因：同一入口四跑在 `991deb55` 上每跑约 10.2–11.5s，在 `ec92a2b0` 上干净单跑每跑约
  18–20s（journal 总数逐源相同；精确值见两套产物各自 `meta.txt` 的 `wall_ms_total`）。同期机器上
  有他窗构建负载，未做剖析，不下结论。
- 参照读数目录 `out-991deb55/` 是六源版生成器产物（无 `journal_drive.tsv`），现行重数脚本不适用于它。

## 实现范围（文件面）

- 新增：`crates/war3/tests/melee_stopmap_e0269.rs`（用例与门）、`crates/war3/tests/stopmap/{mod,dump,select,lane,run,report,check,corpus,classify,table,synthetic}.rs`
  （入口复刻／选行规则／落盘／回读核验／归类侧表／汇总表／合成自检）、`evidence/parsers/e0269-stopmap-recount.py`
  （独立重数，第二通道）。
- 文档：本任务记录；`docs/evidence/e0269.md` 文末认领块＋消费注记（事实正文零改）；对局台账文末追加一节
  （R87——轮号取提交时盘面已占最大值＋1：R84＝REMAIN7-EV、R86＝AIDRIVE-EV 在途）；`docs/TRACKS.md` 台账末节
  索引行＋「停点盘点派刀输入」一行（按 HEAD blob＋本窗增量构造，不写回有他窗在途改动的工作树文件）。
- 未碰：`crates/war3/src/`、`melee_parity_*` 既有断言、他窗在途文件、`docs/EVIDENCE.md` 索引（零新 E-ID）。
- 套件纪律：短窗不锁测得内容（只锁结构与行数守恒——停点随消费刀推进单调变化，锁内容＝频繁假红）。

## 验证结果

- **提交态**（干净源码：隔离树＝`ec92a2b0` 全量文件＋本窗测试，零他窗改动）：
  - 定向套件 `cargo test --workspace --test melee_stopmap_e0269`：短窗 `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s`；
    长跑 `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 150.31s`（含双跑确定性四跑 `stops.tsv` 字节全等＝是）。
  - 独立重数 `evidence/parsers/e0269-stopmap-recount.py`：短窗四跑、长跑四跑均 `OK: no discrepancies`、末行 `ALL OK`。
  - `cargo check --workspace --all-targets`：`Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.59s`，`check exit=0`，日志零 `error`。
  - 本套件零 warning（构建日志无 `melee_stopmap_e0269) generated` 行；`war3` 库自身的 18 条 warning 是既有的）。
  - rustfmt `--check`：12 个源文件全过。
- **跨提交一致性**（同一测试、同一语料）：
  - `booty_base`：短窗 `stops.tsv` sha256 `521fd39a764915db…`（0 行）——三处相同
  - `booty_comp`：短窗 `stops.tsv` sha256 `14e7461396f99e43…`（2 行）——三处相同
  - `lt_base`：短窗 `stops.tsv` sha256 `521fd39a764915db…`（0 行）——三处相同
  - `lt_comp`：短窗 `stops.tsv` sha256 `14e7461396f99e43…`（2 行）——三处相同
  `dbbf6c89`＝干净隔离树终跑（读数摘抄 `out-dbbf6c89-readings.txt`）；`ec92a2b0`＝同上（本次正式读数）；
  主目录＝混合工作树。长跑 `stops.tsv` 在 `dbbf6c89` 与 `ec92a2b0` 上逐跑同哈希＝是（comp 两图
  `619ed5c99d6c5e4f…`、base 两图空表）。
- **主目录核对**：①混合工作树（当时 HEAD `ec92a2b0`＋他窗在途改动）：短窗 4/4、重数 ALL OK、`cargo check
  --workspace --all-targets` 0 error——只作交叉核对，按协作纪律不当作提交态验证；②收班时提交基已到 `4316521e`
  （其间 `crates/` 改动只有 LAN 子屏窗的 `glue/{lansession,mapinfo}`、`menuflow/*`，本套件不依赖），主目录
  `crates/` 与该 HEAD 逐字节一致时再核：短窗 4/4、停点哈希相同、重数 ALL OK、`cargo check --workspace
  --all-targets` 0 error。长跑未在 `4316521e` 上重跑（读数仍取 `ec92a2b0` 干净树）。
- 全量 `war3rs.ps1 test` 未跑（单刀收尾口径：只跑触及套件；全量归收班／验收级）。

## 收尾记录（2026-12-04）

- 落库提交 `5f4d18d8`（基 `4316521e`；17 文件：测试 12＋重数脚本＋任务记录＋`docs/evidence/e0269.md`／对局台账
  R87／`docs/TRACKS.md` 三份「HEAD＋本窗增量」blob）；推送 `4316521e..5f4d18d8 main -> main`，
  `git ls-remote origin main` 同哈希；逐文件核对提交 blob 与工作树源字节一致。
- 台账轮号＝R87（R84＝REMAIN7-EV 已入库 `7dc9ab13`、R86＝AIDRIVE-EV 盘面在途未入库）。`docs/TRACKS.md` 的工作树
  文件含他窗在途改动，本窗增量只进提交、未写回工作树——后续窗口从 HEAD 重构该文件时带上「R87＝…」前缀与
  「停点盘点派刀输入」行即可。
- `.local/melee-stopmap-20261203/` 保留件：`out/short`、`out/long`（`ec92a2b0` 正式读数全套产物）、
  `out-991deb55/long`（AI-DRIVE-W 落地前参照，六源版产物）、`out-dbbf6c89-readings.txt`（`dbbf6c89` 干净终跑
  读数摘抄）、终跑与主目录核对日志（`run_short_final.log`／`run_long_final.log`／`recount_*.log`／
  `check_tree.log`／`check_main2.log`／`build38.log`／`*_main_short2.log`）、`scratch/splice_stopmap.py`
  （任务记录两对标记的重嵌脚本）。隔离树已拆（Junction 先删，主目录 `testdata` 完好；余 6 个
  `build_script_build.exe` 系统拒绝删除〔WinError 5，已知现象〕，约 1.2 MB，未再重试）。
- **TRACKS 增量被盖与恢复**：`17513329`（AIDRIVE-EV，R86）入库时以旧工作树版重构 `docs/TRACKS.md`，盖掉了本窗
  `5f4d18d8` 的两处增量（台账末节索引行的 R87 前缀、「停点盘点派刀输入」行）；台账与证据档是文末追加，未受影响。
  处置：在当前 HEAD blob 上与 R86 增量合并后重构造、补提交（`git log`「恢复 STOPMAP-W 的 TRACKS 增量」）。
  教训（入项目记忆）：共享长行文档的提交方若从工作树旧版而不是 HEAD 重构，会回滚别人已入库的增量——提交并推送后
  要回读 HEAD，核对自家增量仍在。
