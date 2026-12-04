# AIDRIVE-CONT-W：E-0330 增补二 §3.1–3.7 消费——AI 线程首跑→Sleep 挂起→GameTick 唤醒→续跑全链（纯消费写码窗）

- 日期：2026-12-04；轨道：对局线（TR-BATTLE，台账 **R90**——派工时拟 R89，但执行期 HEAD 前进至 `4cd45434`〔AIG12-V 复验窗已占 R89〕，故顺延 R90；接 R88 AIG12-W）；任务书＝用户派工「消费 E-0330 增补二，完成 AI 线程从首次执行到 Sleep 挂起、GameTick 定时唤醒、从保存位置续跑的链路」。
- 性质：纯消费写码（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉/OCR/截图推断）。消费在库证据：E-0330 增补二 §3.1–3.7＋E1–E8；交叉 E-0231 定时器族 1；E-0211 J3 执行链（op 预算＝派发条数）。
- 开工基线：HEAD `3923ba70`（AIG12-W 已落，G12 已合入——`AiScriptUnitSource::ai_script_unit`／`AiCompiledUnit`／`AiThreadDrive::set_source` 的生产调用方在 `game_client/script_bootstrap.rs`）。二进制哈希核对一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。两份摘要 SHA-256 核对一致：`e0330-drive-static.txt`=`352ddef0dde925c6db9614c6f0504f0ba7811fae118b060aa3f72820e1260597`、`e0330-drive-emu.txt`=`2d06d0c015456dc3160db2a9e480f945ed2ff800a455a32acd1ed883ed3a5593`。
- 他窗在途（不碰）：`crates/war3/src/menuflow/{assemble,options_widgets}.rs`、`render/{atlas,mod,frameui/text}.rs`、`font/metrics.rs`、若干 `tests/font_*`、5 个 `tmp_*` 探针（R88 同口径；正式数走隔离树）。

## 目标

把 R82 留作 Pending 的驱动后段接上：`CAiThread::Run` 的返回码分叉、`Sleep` 返回码 3 的真挂起、`ScheduleTimer`→E-0231 GameTick 定时器族 1 的一次性 `0xd01bf` 投递、`OnTimer` 世界活跃门＋暂停门、`FUN_6f7e2f60/6f7e2fa0` 的 run_init／续跑优先、`code!=0` 线程进入与续跑、`EvalHeroSkill` 临时子 VM、G10 空上下文分类（禁回退玩家槽 0）。

## 证据契约（先写后码）

| # | 契约（增补二） | 产品落点 | 验收向量 |
|---|---|---|---|
| C1 | `Run@0x6f890960` 返回码：2→`ScheduleTimer(1.0)`、3→`ScheduleTimer([thread+0x28])`、其余不重排；两种情形槽恒占用（`S1.5–S1.7`） | `world_runtime/ai/drive.rs::run_thread` | D01–D10 |
| C2 | `ScheduleTimer@0x6f892360`→族 1 堆、`0xd01bf`、one-shot、target=本线程；旧单作废 `|=0x10000`；`<=0` 钳 `0x38d1b717`；`>120` 分块＋软浮点余量 | 新 `world_runtime/ai/timer.rs`＋`drive` 记账 | T01–T07 |
| C3 | `OnTimer@0x6f8924a0`：世界活跃门（`[0x6fbe4238]`∧`[+0x3e0]`）＋事件号；暂停门 `!=0`（含负）→重排 `1.0s`；否则 `Run` | `AiThreadDrive::on_thread_timer` | T05/T07、A12 |
| C4 | `0x6f8a1ac0→0x6f8953d0` 只排空延迟单位单，与线程定时解耦（不并入 OnTimer 路由） | 不做接线，注释与测试负证 | Q01–Q03 |
| C5 | `StartThread@0x6f89dc10`：满 6 槽零副作用；首空槽派生独立子 VM；`Init` 同步直跑 `Run`；嵌套 `StartThread` 栈式保存/复原 `[0x6fbf1854]` 与 `[+0x29c]` | `drive::run_thread`＋`start_child` 让步点 | S01–S04 |
| C6 | `FUN_6f7e2fa0` 五参（args/out/op_limit/未用/force_fresh）、永不 `<init>`、`pc!=0&&p5==0` 续跑、`ret∈{2,3,4}` 保 pc 与帧、其余复原旧 pc | `drive::run_thread` code≠0 支 | F01–F05 |
| C7 | `Sleep` 两步严格序（先挂起旗后时长）＋解释器 `0x15` 后 `+0x34→3`、`+0x3c→4`、预算耗尽→2，三者均留下一条指令的 pc 与帧栈；入口清挂起旗 | `stream_vm` 0x15 臂＋`ai_natives/entry.rs` | P01–P06 |
| C8 | `FUN_6f7e2f60`：`p3!=0 && pc!=0` 续跑优先（跳 `<init>`、预算 300,000）；`pc==0` 时名查不中返 5 且零 `<init>`；`run_init=1` 逐 `<init>` 各 300,000 | `drive::run_thread` code==0 支 | R01–R05 |
| C9 | `EvalHeroSkill`：`threads[0]`/`[+0x40]` 空返 0；切当前线程（不改 `+0x29c`）→置 `cur_hero`→临时子 VM→`FUN_6f7e2fa0`→销临时 VM→清 `cur_hero`→复原→返 ret | `drive::eval_hero_skill` | H01–H04 |
| C10 | G10 空上下文：15 无关／20 守卫 void／7 守卫返 0（`TownWithMine==0`）／82 无守卫→**产品显式失败，零回退槽 0** | `ai_natives/mod.rs` 集中分类＋`nullctx` 表 | N01–N35（8 无守卫抽测 + 全 124 分类哈希） |
| C11 | 真档 `{common.j, common.ai, human.ai}` 经实际 VM：首遇 `Sleep` 返 3、挂起期不执行后续、到期从保存 pc 续跑；`<init>` 计数 | `battle_ai_drive_corpus_e0330` 新例 | §3.7③ |
| C12 | `0xd01bf` 投递到线程定时器（不经 `CAiPlayer::OnEvent`）；AI 线程定时器与玩家延迟订单定时器各自接线 | `timer.rs`＋`tick_exec::on_game_tick` 步进点 | Q01–Q03 负证 |

## 代码边界（本窗文件面）

1. `crates/war3/src/script_runtime/stream_vm.rs`：`Frame` 加 `Clone/PartialEq/Debug`；新 `VmResumeState{pc,slots,frames}`＋`StreamVm::resume`/`take_state`；`0x15` 臂后消费挂起/同步等待旗标→返 3/4；AI 子线程让步（产品内部退出码）；新退出码常量落 `jass/stream.rs`。
2. `crates/war3/src/jass/stream.rs`：`EXIT_SUSPEND=3`、`EXIT_SYNC_WAIT=4`。
3. `crates/war3/src/script_runtime/tick_exec.rs`：`TickExecCore.ai_suspend/ai_sync_wait`＋`NativeBridge` 三方法实现；`on_game_tick` 尾步进 AI 线程定时器；`ai_thread_timer` 门参数透传。
4. `crates/war3/src/world_runtime/ai/{timer.rs(new),drive.rs,player.rs,mod.rs}`：定时队列（分块/作废/软余量）、`run_thread` 全链、`AiThread.vm`/`sleep_duration`/`resumes`/`init_runs`/`last_disposition`、`eval_hero_skill`。
5. `crates/war3/src/script_runtime/ai_natives/{entry.rs,mod.rs,nullctx.rs(new)}`：`Sleep` 两步序、`StartThread` 记账、G10 集中分类（124 名机械表）。
6. 测试：`battle_ai_drive_e0330.rs`（改按新契约＋新增分块/唤醒/嵌套/code 线程）、`battle_ai_drive_corpus_e0330.rs`（真档挂起—续跑）、`game_client_ai_g12_e0330.rs`（200 帧／`STOPMAP_FRAMES=24000` 双档读数）、`stopmap/{select,synthetic}.rs`（`DriveNote` 枚举改形的编译兼容）。
7. 文档：`docs/evidence/e0330.md` 消费注记、`docs/EVIDENCE.md` E-0330 行、`docs/TRACKS.md` TR-BATTLE 己句，台账 R89。

## 已知未闭合（登记，不猜）

- **U-AIC1**：`0x6f053df0`（软浮点 `fmod`）体未转录。T03 钉引擎值 `250.5f mod 120.0f = 0x4128000c`，产品用已转录软原语 `soft_sub(dur, soft_mul(chunks,120))` 复算＝`0x41280000`（差 12 ulp）。分块段数与余量段结构按证据；仅末位差登记为已知偏差，触发取证窗补体。
- **U-AIC2**：`CAiThread` 存档面（`[+0x254]` 六槽与 `CAgentTimer+0x14/+0x18`）无 save 载面——本窗定时队列不入 `world_state` 线格式，登记为 P2 存档面待补。
- **U-AIC3**：`EvalHeroSkill` 上游（`0x6f88e230` 英雄未用技能点循环）属英雄系统事件回调，本窗只交付产品入口与向量，世界层调用点沿留。
- **U-AIC4**：`0xd01c2` 敌基地扫描/自杀定时（`CAiPlayer+0x6c`）与线程定时器的接线同理已分开，扫描体 U-AI3 沿留。

## 验证与结果（回填）

- **隔离树口径**：执行期 HEAD 前进到 `4cd45434`（AIG12-V），他窗 `menuflow/{lan,lan/lmjoin_summary,lan_net}.rs` 在途改字段（`LanGameEntry+adv_flags/game_type/stat_decoded`），`runtime.rs` 初始化未跟上→lib 编译红（`E0063`，菜单线，非本窗）。按 R88 先例走隔离树：`.local/verifytree`（`git archive 4cd45434` ＋本窗 19 文件＋独立 `CARGO_TARGET_DIR`），不碰他窗在途、不建 worktree。
- **`real_arg` 归一（真档语料实证）**：`common.ai` 的 `Sleep(2)` 等整数字面量在产品编译器下部分标 `INTEGER(4)`（value=2）、部分标 `REAL(5)` 但 value 仍是整数 2（位模式解＝3e-45 次正规）。按槽型＋次正规域（0<bits<0x0080_0000）归一为数值；正规 real 位模式（如 0.1f=0x3dcccccd）不受影响。落点 `ai_natives/mod.rs::real_arg`。
- **两图短窗读数（主目录 200 帧，接线诊断期；AIDRIVE_PROBE 临时探针已删）**：Booty Bay／Lost Temple 带电脑槽。`fam1_now=fam0_now=5.000s`、`fam1_ticks=600`、`timers={armed:17,cancelled:0,rearmed:0,fires:12}`、`pumped=600`（补齐三读数＋开跑站链＋`register_tick_handlers` 后族 1 时间轴推进）；线程读数 `runs=2,resumes=1,init_runs=1,last_code=3,resume_pc=Some(12112),suspended=true`；17 条 `ThreadStep` 注记（1 首跑＋1 续跑＋挂起/续跑交替）。睡眠时长归一后为 0.1/1/2/3/100 秒，续跑计数正常递增。
- **同域回归（隔离树，HEAD `4cd45434`＋本窗 19 文件＋独立 target＋testdata junction；`--message-format short`）**：
  - `battle_ai_drive_e0330`＝**20/20**（含 H01–H04 三例 `eval_hero_skill_*`、Sleep 返 3 保 pc、定时唤醒续跑、250.5s 分块、门控、满槽、空上下文显式失败、返回码域）。
  - `battle_ai_e0330`＝**56/56**（B 组命令栈／GetAiPlayer 空上下文改判据后全绿；初跑 2 例失败系隔离树缺 testdata 语料，junction 后复跑 56/56）。
  - `battle_ai_drive_corpus_e0330`＝**4/4**（真档三文件编译＋结构不变量＋`human.ai` 首遇 Sleep 返 3／到期续跑）。
  - `melee_stopmap_e0269`＝**11/11**（`DriveNote` 枚举改形后 select/synthetic 映射全绿）。
  - `game_client_ai_g12_e0330`＝**4/4**（两图 × 带电脑生产链＋`two_maps_two_frame_tiers_ai_thread_frontier`）。
  - 以上五目标合计 **95/95**，命令均为 `cargo test -p war3 --test <目标> --message-format short`，退出码 0。
- **两图 200 帧读数（`AIDRIVE_FRAMES` 缺省；隔离树 `--nocapture`，退出码 0）**：
  - Booty Bay（电脑槽 1 / human.ai）：`fam1_now=fam0_now=5.000s`、`fam1_ticks=600`、`timers={armed:16,cancelled:0,rearmed:0,fires:11}`、`pumped=600`；线程读数 `runs=2,resumes=1,init_runs=1,last_code=3,dispatched=36,resume_pc=0x2f50(12112),suspended=true`；5 线程在册，首跑 1＋续跑 1＋挂起/续跑交替 16 条注记。睡眠时长归一后 0.1/1/2/3 秒。
  - Lost Temple（电脑槽 1 orc.ai／槽 2 human.ai）：`timers={armed:33,cancelled:0,rearmed:0,fires:23}`；两槽各 `runs=2,resumes=1,init_runs=1,last_code=3,dispatched=36`、`resume_pc=0x2f86(12166)/0x2f50(12112)`、挂起中；5 线程/槽，首跑＋续跑＋交替 33 条。
  - **下一处真实停点**：两图主线程均停在 `Exit 3`（Sleep 挂起）＋`suspended=true`＋`resume_pc≠0`——即链已推进到「挂起—定时唤醒—自保存 pc 续跑」循环内，非 R82/R88 的 `Exit 2/300000＋CodeRunPending` 死停点。
- 长档 `AIDRIVE_FRAMES=24000`（隔离树 `--nocapture`，退出码 0，`finished in 68.02s`）：Booty Bay `fam1_now=600.000s,fam1_ticks=72000,timers={armed:1508,fires:1503},pumped=72000`、线程 `runs=7,resumes=6,init_runs=1,last_code=3,dispatched=4,resume_pc=12112,suspended=true`；Lost Temple `timers={armed:3012,fires:3002}`、两槽各 `runs=7,resumes=6,init_runs=1,last_code=3,resume_pc=12166/12112,suspended=true`。**两档结论一致**：240 秒（200 帧）与 600 秒（24000 帧）均稳定停在 `Exit 3` 挂起循环，续跑计数随定时到期持续递增，无卡死/无 pc 丢失。

- **提交号**：`b0b7037d`（24 文件；`sentinel --fix` clean → `window_stage.py commit`；两 BLOBFILE 文件 EOL 归一后提交字节读回核验含本窗改动）。本窗工作树干净退场。
