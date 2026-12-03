# AI-DRIVE-W：AI 线程驱动路径接线（E-0330 Q2.3 直跑部分；纯消费写码窗）

- 日期：2026-12-03（夜）；轨道：对局线（TR-BATTLE，台账 R82——原拟 R81，让号见「验证结果」）；任务书＝`.zcode/plans/parallel-development-prompts-20261203.md`「AI-DRIVE-W」节
- 性质：纯消费写码（零 REA job、零新 E-ID、零 War3.exe 启动/attach）
- 开工基线：`git fetch` 后 HEAD＝origin/main。开工时＝`dbf39e2f`；期间 GREEN-W 收班入库 `991deb55`（纯测试面＋文档，零 `crates/war3/src/` 改动）；正式数基准＝`1c8edd83`（WARP-BISECT-W，纯文档两文件，与本窗零交集）；提交基点＝`30d87027`（E0331b-EV，文档与证据五文件，零 `crates/` 改动）。目标二进制哈希核对一致（Game.dll `e04d1716…`、War3.exe `487622df…`）。
- 他窗在途（不碰）：开工时 GREEN-W 在途；之后为 LAN 子屏消费窗（`menuflow/{assemble,lan,runtime,maplist}.rs`、`menuflow/lan/`、`tests/menu_lan_subscreen_e0331.rs`）、ITEM2-EV（`docs/evidence/e0309.md`）、E0331b-EV（`glue/mapinfo*`、`docs/evidence/e0331.md`）、RNG-EV——与本窗文件面零交集。

## 目标

把 E-0330 Q2.3 的 AI 线程驱动路径里**证据闭合且向量覆盖**的部分接进产品，使 `StartMeleeAI／StartCampaignAI` 之后线程不再零调用方；未覆盖的返回码分叉与未证的排程/重启一律留显式 Pending 并登记空洞。

## 证据 ID 与资源/REA 依赖

- `docs/evidence/e0330.md` Q1.2（启动链/三文件编译单元/独立 VM/StartThread）、Q2.2（字段表）、Q2.3（当前线程上下文与 6 线程调度器）；增补一 Q3.1（心跳分发）。
- `evidence/summaries/e0330-ai-natives-{static,emu}.txt`（35/35、78/78；SHA-256 钉值在 `world_runtime::ai::{E0330_NATIVES_STATIC_SHA256,E0330_NATIVES_EMU_SHA256}`）与 `evidence/summaries/e0330-ai-deep-emu.txt`（A04）。
- `docs/evidence/e0211.md` 增补J（J3 执行链）：`evidence/summaries/e0211j-execchain.txt` §2（AI 侧三文件变体 `FUN_6f8a0b00`）、§4（解释器主环/op 预算＝派发条数/超限返 2/`0x15` 后 `inst+0x34≠0→返 3`）、§5（run-by-name 形参对位与 300000 三处硬编码）；raw `evidence/raw/out-20261114051033-e0211j-c-thunk-f3e8.json`（`FUN_6f890960` 伪码，sha256 `c34e8d6a…`）与 `out-20261114050401-e0211j-a-execchain-lccn.json`（`FUN_6f8a0b00` 伪码）。
- `evidence/summaries/e0250e-cells-scan.txt`（全 .text 机械扫描：`fn=0x6f890960` 内 `0x6f890a2d: push offset 0x6fbb81d8 → call 0x6f892360`）。
- `docs/evidence/e0327.md` Q3（`0x6f7e3b90` 写 TLS 槽 5 栈顶帧三字段）——仅作 Sleep native 语义旁证，本窗不消费其帧布局。
- `evidence/summaries/e0130-mpq-effective.txt`（`Scripts\common.j`／`common.ai`／`human.ai` 生效行：源 MPQ／字节数／sha256）——语料套件机械对账源。
- 产品只读对照：`world_runtime/ai/{mod,player,tactical}.rs`、`script_runtime/tick_exec.rs`、`script_runtime/ai_natives/{mod,entry}.rs`、`script_runtime/{boot,stream_vm}.rs`。

## 开工第一步：证据闭合核查（任务书①②③，逐条）

### 向量覆盖核查（任务书「先核哪几节覆盖 Run／OnTimer 的返回码路径」）

| 路径 | 真字节向量 | 静态锚 | 结论 |
|---|---|---|---|
| `CAiThread::OnTimer@0x6f8924a0` 暂停门：`[CAiPlayer+0x1d8] != 0`→调一次 `ScheduleTimer(&1.0f@0x6fbb81d8)`、不 Run、返 1；`== 0`→调一次 `Run(ecx=thread)`、不重排、返 1 | **natives-emu A12**（`probe_e0330_ai_natives_emu.py` L287–297：钩 `0x6f892360`/`0x6f890960` 截调用） | `cmp [eax+8],0xd01bf`、`cmp [eax+0x1d8],0` | **可落码** |
| 心跳分发 `0x6f89df90`：`0xd01bf`→case `0x6f8953d0`，eax=1 | **deep-emu A04** | case 表 | 仅证明路由到 `0x6f8953d0`（`0x6f8a1ac0` 咱子）；其后到哪个线程的 OnTimer 未证 |
| `CAiThread::Run@0x6f890960` 返回码分叉：VM 返 2→`ScheduleTimer(&1.0f)`；返 3→`ScheduleTimer(&[thread+0x28])`；其他→不重排 | **无**（emu 探针把 `Run` 整体钩成替身 L233–237，从未执行其体） | `push 0x493e0`、`mov edx,0x6f96fbe0`、`call 0x6f892360`（35/35）；cells-scan 单一 `push offset 0x6fbb81d8@0x6f890a2d` | **不落行为码**（伪码级，见 G1） |
| `Run` 入口：`code==0` 跑 `"main"`、`op_limit=300,000` | 无 | 同上三锚（静态锚行 `CAiThread_Run (0x6f890960) runs 'main'/code with op_limit=300000 (0x493e0)`） | 按任务书「可直跑部分」接（值取锚）；`run_init=true` 只有在档伪码 `FUN_6f7e2f60(0,1,1,300000)`＋J3 §5 形参对位——**伪码级**（G8） |
| `StartThread@0x6f89dc10` 首空槽／满 6 丢弃 | 无 | `lea esi,[eax+0x254]`、`cmp ebx,6` | R79 既有产品承载，本窗不改其判定，只经驱动走一遍并钉测 |
| `EvalHeroSkill@0x6f892030` | 无 | — | 不在本窗面，不动 |

### ① `0xd01bf` 排程原语在产品侧有无已证承载 → **无**

- `CAiThread::ScheduleTimer@0x6f892360`（`ret 4`）全库无体级证据：只在两份探针里以钩子替身／call 目标出现；它用哪个定时器原语、挂在哪个 agent 槽、每帧谁推进、何时到期，均未取证。
- 投递链只到「`0x6f89df90` 把 `0xd01bf` 路由到 `0x6f8953d0`（deep A04）」；`0x6f8a1ac0` 体未取证，定时器到点后哪个/哪些线程的 `OnTimer` 被调未闭合。
- 产品侧定时器域（`tick_exec::timer_domain` 四族，E-0231 v..ad 轮／E-0211 增补Q）与 `0xd01bf` 之间没有任何在档连接；`now` 值源写方未证（E-0231 未决⑧）。
- 处置：**Sleep／超限的重启留显式 Pending**（驱动不排定时、不自动重启）；A12 暂停门只接「宿主显式投递 `0xd01bf` 事件」的入口。空洞登记见 G2/G3。

### ② op 限额的计数口径 → **已有证据化实现**

- E-0211 J3 §4（解释器 `FUN_6f7f1a20` 全汇编 raw `…-e-interp-y693.json`）：主环每派发一条指令字计 1（含无臂空穿的 opcode），`r0 >= inst+0x44` 预算即清理返 **2**。
- 产品 `stream_vm::dispatch_loop`：`dispatched >= op_limit → EXIT_OP_LIMIT(=2)`，每次取指后 `dispatched += 1`；`VmExit.dispatched` 透出条数。`AI_OP_LIMIT=300_000`（`0x493e0`）与 `BOOT_OP_LIMIT` 同值（E-0211 J3 §5 三处硬编码含 `FUN_6f890960`）。
- 限制（如实）：产品 VM 退出即弃（`run_named_in` 每次新建 `StreamVm`），引擎续跑体 `FUN_6f7f1970`（`inst+0x20≠0` 续跑）未承载——属重启 Pending 的一部分（G7）。

### ③ 当前线程上下文 `[0x6fbf1854]` 在产品侧对应什么 → **只对应消费侧，写方无证据；现有兜底无证据**

- 向量覆盖的是**读方**：`GetAiPlayer`（B10 经 `[0x6fbf1854]→CAiThread+0x2c→CAiPlayer+0x24`；B11 无效 agent→-1）、`SetNewHeroes／SetReplacementCount` 空上下文 no-op（C17）、`WaitGetEnemyBase`（W01）。
- **写方**：e0330.md Q2.3 记「`Run` 保存/切换 `[0x6fbf1854]` 与 `[CAiPlayer+0x29c]`」，但在档 `Run` 伪码（E-0211 J3 raw `c-thunk-f3e8`）只对 `CAiPlayer+0x29c` 做保存/切换/恢复，**没有任何写 `[0x6fbf1854]` 的语句**；全库 raw／摘要再无第二处写方（emu 探针是手工 `m.w32(G_CUR_AI_THREAD, …)`）。→ 勘误候选 G11，空洞 G4。
- 产品：`AiWorldState.current_slot: Option<i32>`（只记玩家槽，无线程身份），开工时唯一写方 `entry::on_thread_timer` 零调用方 ⇒ 生产路径恒 `None`；`current_ai_slot(core)=current_slot.unwrap_or(0)` 的槽 0 兜底无证据对应（原版空上下文行为只有 B11/C17 三名有向量）。线程身份由 `AiPlayerState.cur_thread_idx`（`+0x29c`）承载。
- 处置：驱动首跑时置 `current_slot=Some(玩家槽)` 并切/恢复 `cur_thread_idx`，使已向量化的读方（B10/C17/W01）取到正确玩家；`current_ai_slot` 的兜底不改（改它等于猜其余 native 的空上下文行为），只把注释改实并登记 G10。

## 实现范围（以证据闭合与向量覆盖为界）

**接的（直跑部分）**

1. `StartMeleeAI／StartCampaignAI` 桥臂（`script_runtime/ai_natives/entry.rs`）只登记启动请求：玩家槽＋脚本名（脚本名经桥内字面量串表 `TickExecCore::literal_text` 解析；运行期串不达桥记 `None`→装载必败 `NameUnavailable`，不猜名）。二次启动幂等忽略沿 R79。
2. 新子模块 `world_runtime/ai/drive.rs`（`AiThreadDrive`）——宿主 run／帧泵返回后（产品承载约束：native 臂内不可重入第二个 VM；原版首跑时点未证，G5）：
   - 装单元：按在册脚本名向宿主供给面 `AiScriptUnitSource::ai_script_unit(&str)` 取已编译三文件单元（编译器模块不入 lib，沿 `script_bootstrap`／tests `#[path]` 口径），装载遍后建每玩家独立 VM（`+0x24c` 实例的产品面：编译产物＋会话全局表/串堆）。未装供给面→`DriveNote::ScriptSourceUnavailable`（每玩家一次，迟装不丢请求）；供给面失败／装载遍失败→`UnitFailed`（已判失败不重试）。
   - 首跑：对 `code==0` 且未跑过的线程以 `run_init=true, op_limit=AI_OP_LIMIT` 跑 `"main"`；运行窗内切/恢复 `[CAiPlayer+0x29c]` 与当前 AI 槽；桥内字面量串表切到本单元、宿主表由调用点恢复；VM 返回码原样落线程 `AiThread::last_exit: Option<ThreadRunExit{code, dispatched}>`（名查不中＝返回码 5／派发 0）；结构化失败落 `DriveNote::VmError`（分 `<init>`／`main` 两阶段），不吞错。
   - A12 暂停门：`thread_timer(core, slot, idx)`→`entry::on_thread_timer`（纯判门；自此有调用方，且不再漏置当前槽）。`Reschedule(1.0)` 只记 `TimerReschedulePending`；`Run` 时未跑过的 `"main"` 线程走首跑，已跑过的记 `TimerRestartPending`（续跑体未承载，不从函数头重跑）。
3. `script_runtime/tick_exec.rs`：`TickExecDomain` 加 `pub ai_drive: AiThreadDrive`、`drive_ai_threads()`／`ai_thread_timer()` 两入口（取走/恢复宿主字面量串表），调用点两处（`run_named_full` 尾、`on_game_tick` 尾）；不拆分、不加 journal op（回放带不变）。
4. `world_runtime/ai/mod.rs`／`player.rs`：`start_ai_script(slot, Option<String>)`；`AiPlayerState::script_name`；`AiThread::{runs, last_exit, sleep_requested}`＋`return_code_disposition()`（恒 `EvidencePending{code}`）；`ThreadRunExit`。

**留显式 Pending 的（驱动不做，结构化记录）**

- Run 对返回码的处置：任何码都不重排、不收尾、不释放槽（G1）。
- `0xd01bf` 排程与 Sleep／超限重启（G2/G3/G7）。
- `code≠0` 的按码执行（`FUN_6f7e2fa0` 仅伪码，G6）：这类线程只登记 `CodeRunPending`（每线程一次）、不执行。
- VM 挂起返 3：`Sleep` 臂只把请求时长记到当前线程（`sleep_requested`），不置等待态、不排定时；产品 VM 会继续执行过 `Sleep`（已知偏差，`stream_vm.rs` 不在本窗文件面）。
- 宿主供给面未装（生产路径当前即此态）：记 `ScriptSourceUnavailable`，线程不执行。`world_entry` 不在本窗文件面——装供给面归入口面属主（须按 E-0130 生效序取三文件，见下「另记」）。

**R79 旧账更正（在文件面内）**：`AiWorldState::start_ai_script` 原给首个 AI 玩家分发 VM 代号 0，与字段「`+0x24c` 0＝未创建」及在档 `StartScript` 伪码 `[+0x24c] != 0 → FUN_6f89dc10(0)` 门相抵；改为自 1 起分发（既有钉测 `ai1_start_script_idempotent` 直调 `AiPlayerState::start_script(7)` 不受影响）。

**改正的不实注释（以实际接线为准）**

- `entry.rs`：`on_thread_timer`「由 tick_exec 的 `0xd01bf` 定时事件驱动」→显式事件入口、排程未证；`StartMeleeAI` 臂与 `Sleep` 臂注释。
- `ai_natives/mod.rs`：`current_ai_slot` 的「与引擎 `GetAiPlayer` 的生效面一致」→兜底无证据（G10）。
- `world_runtime/ai/{mod,player}.rs`、`world_runtime.rs`：`Sleep`/`0xd01bf` 定时重排的宣称改为实况；`on_vm_return`／`ThreadRunStep`／`waiting`／`sleep_remaining` 标为 R79 静态读法承载、驱动不调用。
- R79 既有 `AiThread::on_vm_return`／`ThreadRunStep`／`waiting`／`sleep_remaining` 不删不改（`battle_ai_e0330` 既有钉测在案）；去留待 G1 向量后裁决。`ops_used` 无证据来源，不填。

**文件面（实落）**：`crates/war3/src/world_runtime/ai/{drive.rs(新),player.rs,mod.rs}`、`crates/war3/src/script_runtime/tick_exec.rs`、`crates/war3/src/script_runtime/ai_natives/{entry.rs,mod.rs}`、`crates/war3/src/world_runtime.rs`（注释）、`crates/war3/tests/battle_ai_drive_e0330.rs`（新，11 例）、`crates/war3/tests/battle_ai_drive_corpus_e0330.rs`（新，3 例）；文档：`docs/evidence/e0330.md`（文末认领块＋消费注记）、`docs/EVIDENCE.md`（E-0330 开发列）、`docs/TRACKS.md`（三行）、对局台账 R82 节、本记录。任务书文件面之外只多碰了 `ai_natives/mod.rs` 与 `world_runtime.rs` 两处注释（均「tick_exec 驱动」类不实宣称的同源句）。

## 未决项（登记空洞，不投 job）

| # | 地址／体 | 所需输入 | 所需输出 |
|---|---|---|---|
| G1 | `CAiThread::Run@0x6f890960`（体约 `0x6f890960..0x6f890a60`）返回码分叉 | 钩 `FUN_6f7e2f60`/`FUN_6f7e2fa0` 令 eax∈{1,2,3,4,5,7}，`[thread+0x28]` 置时长 | `ScheduleTimer@0x6f892360` 调用次数与实参（`&1.0f` 或 `&thread+0x28`）、其他码时是否销毁线程/释放槽、`[CAiPlayer+0x29c]` 恢复位 |
| G2 | `CAiThread::ScheduleTimer@0x6f892360`（`ret 4`） | 时长指针 | 所用定时器原语（疑 `0x6f043700` 族，未证）、agent 槽偏移、事件 id、每帧推进方与到期判定 |
| G3 | `0x6f8a1ac0`（`0x6f8953d0` 咱子目标） | 事件 `{+8:0xd01bf}` 投递到 `CAiPlayer` | 调哪个/哪些线程的 `OnTimer@0x6f8924a0`、调用序 |
| G4 | `[0x6fbf1854]` 写方 | — | 写站地址与时点（疑 `StartThread@0x6f89dc10`／Sleep native `0x6f8a1400`，未证） |
| G5 | `CAiPlayer::StartThread@0x6f89dc10` | 6 槽各态 | 新线程首次 `Run` 是否同步直跑；满 6 槽第 7 次的返回/副作用（现仅结构锚） |
| G6 | `FUN_6f7e2fa0(0,0,300000,0,0)` | `code≠0` | 五参含义、是否先跑 `<init>`、续跑条件 |
| G7 | 解释器 `0x15` 臂（`inst+0x34≠0→返 3`）与 `0x6f8a1400`／`0x6f7e3b90`；续跑体 `FUN_6f7f1970` | `Sleep(r)` | 挂起帧三字段与 `thread+0x28` 的写入序；续跑起点与预算 |
| G8 | `Run` 的 `FUN_6f7e2f60(0,1,1,300000)` | — | 第 2 参是否即 run_init（现按 E-0211 J3 §5 形参对位推得＝1，伪码级）；有 pc 时续跑优先的实测 |
| G9 | `CAiThread::EvalHeroSkill@0x6f892030` | — | 临时线程创建/销毁与 `cur_hero` 置清序（不在本窗面） |
| G10 | `[0x6fbf1854]` 为空时各 AI native | 空上下文 | 除 B11/C17 外各名的返回与副作用（产品现以槽 0 兜底，无证据） |
| G11 | e0330.md Q2.3「Run 保存/切换 `[0x6fbf1854]` 与 `[CAiPlayer+0x29c]`」 | — | 勘误候选：在档 `Run` 伪码只切换 `+0x29c`；`[0x6fbf1854]` 写方待 G4 |
| G12 | 宿主单元供给面（生产路径未装） | — | 入口面属主在 `world_entry` 装配期按 E-0130 生效序供给 `{common.j, common.ai, 脚本}`；装上后生产路径的 AI 首跑才发生 |

另记（不在本窗改，移交入口面属主）：GREEN-W `991deb55` 提交信息指出脚本车道现读 `war3.mpq` 被覆盖份（`0x7f53_602d`，非 E-0130 生效序）——宿主日后给驱动装单元供给面时须按 E-0130 覆盖序取 `{common.j, common.ai, 脚本}`，不得沿用车道现行取源。

## 观测（不入锚）

- 真档 `{common.j, common.ai, human.ai}`（E-0130 生效表对账字节数与 sha256 一致）三文件单元在产品编译器下可编译：23968 字／1478 符号／1081 条 `unsupported`（common.j＋common.ai 里产品 native 表未收录的声明）。`main` 首跑**派发满 300,000 条以返回码 2 停**，并经 `StartThread` 派生 4 个 code 线程（槽 1–4，Pending）。与「产品 VM 不挂起、越过 `Sleep` 空转至预算耗尽」这条已登记偏差一致（Q2.3 所记原版经 `Sleep` 挂起返 3 后按时长重排）。
- 产品 VM 对 `Sleep` 的现行为是测试样板直接钉出的：`DROWSE_AI`（只调一次 `Sleep(2.5)`）首跑以返回码 1 完成、`sleep_requested==2.5`、无等待态。

## 验证结果

**口径**：他窗在途改 `crates/`（LAN 子屏、mapinfo），主目录全量门含他窗未入库改动、不可代表提交树 → 正式数取隔离树（公共纪律）。**让号**：对局台账原拟 R81，ITEM2-EV 窗先在工作区写入未提交的 R81 节——按「先认领先提交保号、后到让号」本窗改 R82。

**隔离树**：`.local/battle-ai-drive-20261203/iso/`＝`git archive 1c8edd83`＋本窗 13 个文件叠加（源 9＋文档 3＋任务记录 1），`testdata` 为指向主目录的 Junction，独立 `target/`（冷编，`Compiling` 行 >0）；日志 `.local/battle-ai-drive-20261203/iso_{test,nff,build,test_rerun}.log`。基准＝`1c8edd83`＋本窗文件；其后上游 `30d87027`（E0331b-EV）只动文档与证据五文件（`docs/EVIDENCE.md` 一行、`evidence/` 探针与摘要、任务记录），零 `crates/` 改动，提交基点即 `30d87027`。

- `cargo test --workspace --no-fail-fast`：EXIT=101；**359 块 3810 过／1 败／0 忽略**——唯一红＝既有 WARP `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（未裁决，照实留）。相对 GREEN-W 基线（`991deb55` 主目录 357 块 3796/1）恰 +2 块 +14 例＝本窗两套件；库内单测 886/0。本窗套件：`battle_ai_drive_e0330` 11/11、`battle_ai_drive_corpus_e0330` 3/3。
- `./war3rs.ps1 test`：**首跑 EXIT=139**——`menu_band_order_e0274` 测试件在 11 例过了 10 例时进程 `STATUS_ACCESS_VIOLATION`（0xc0000005；未打印的第 11 例 `warp_guard_non_menu_pipeline_unchanged`，该套件并行起 wgpu 设备，只依赖 `model`／`mpq`／`render`，与本窗文件面零依赖），中止前 180 块 2477 过／0 败。**复跑 EXIT=101**：198 块 2575 过／1 败，首红＝同一 WARP，与基线同形；该套件在 `--no-fail-fast` 与复跑中均 11/11——一次性崩溃未复现，如实登记、不归因。
- `./war3rs.ps1 build`：EXIT=0（release，Finished in 1m21s）。
- 耗时：冷编＋test 5m52s、no-fail-fast 4m54s、build 1m22s、复跑 2m15s。

**主目录参考数（含他窗在途，非正式）**：定向 `battle_ai_e0330` 56/56、`melee_closure_audit_e0269` 1/1、`melee_e0278` 11/11、`native_coverage_audit_e0211` 14/14、`evidence_index_format` 5/5（日志 `t_*_*.log`）；`cargo test --workspace --lib` 887 测 886 过／1 败＝他窗在途 `menuflow::lan::subscreen` 未入库单测；`cargo check --workspace --all-targets` 余 2 错均在他窗在途 `tests/menu_lan_subscreen_e0331.rs`——本窗文件面零错零警。LNK1104 一次（lib 测试 exe 瞬时占用），`--no-run` 重试一轮即过。

**格式**：`drive.rs`／两测试文件单文件 rustfmt 已格式化零 diff；`player.rs`／`entry.rs`／`ai_natives/mod.rs` 零 diff；`tick_exec.rs`／`world_runtime.rs`／`ai/mod.rs` 本窗行零 diff（`rustfmt --check` 父模块会连带报子模块；`tick_exec.rs` 余 2 处既有未格式化行属 M2-W——不整文件格式化以免卷入他窗行）。

**边界如实**：生产路径尚未装宿主单元供给面（G12）——本窗接通的是驱动路径与显式事件入口，真实对局里的 AI 首跑要等入口面按 E-0130 生效序装供给面后才发生；`Run` 返回码处置、`0xd01bf` 排程、Sleep／超限重启、`code≠0` 执行、VM 挂起返 3 均为显式 Pending，不宣称还原完成。
