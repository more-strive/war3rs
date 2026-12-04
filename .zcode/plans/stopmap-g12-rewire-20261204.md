# STOPMAP-G12-W：melee 停点套件接入 G12 生产同源 AI 供给路径＋复测重嵌表（测试接线窗）

- 日期：2026-12-04 开工；轨道：对局线（TR-BATTLE，接 R87 STOPMAP-W／R88 AIG12-W／R89 AIG12-V）；任务书＝用户派工「把普通近战停点套件接到与生产一致的 AI 脚本供给路径，重跑两张原版地图并更新停点表」。
- 性质：测试接线与复验（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉/OCR/截图推断；`crates/war3/src/` 零改动）。
- 开工基线核对：
  - 二进制哈希（`testdata/WarcraftIIIFrozenThrone`）＝EVIDENCE 基准一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
  - git 主目录＝混合工作树：HEAD `4cd45434`（R89 收班）；在途改动＝AIDRIVE-CONT-W（R90，AI 续跑窗）的生产文件（`stream_vm.rs`／`jass/stream.rs`／`tick_exec.rs`／`world_runtime/ai/{timer.rs 新,drive.rs,player.rs,mod.rs}`／`ai_natives/{entry.rs,mod.rs,nullctx.rs 新}`）与测试（`battle_ai_drive_*`／`game_client_ai_g12_e0330.rs`／`stopmap/{select,synthetic}.rs`）。
- 本窗文件面（任务书划定）：`crates/war3/tests/stopmap/{lane,run,report,table}.rs`＋本任务记录。`stopmap/{select,synthetic}.rs`、`game_client_ai_g12_e0330.rs`、生产 AI/VM 文件归 R90 窗；套件主文件 `melee_stopmap_e0269.rs` 本刀**零改动**（入口锚 36 行原样保留；新增读数全部走 run.rs meta 面）。

## 目标

消除 R87 登记的测试装配差异——stopmap 车道（B8 复刻入口）不装 AI 三文件单元供给面，致 comp 场景 `D-NOTE ScriptSourceUnavailable{slot:1}`＋`A-UNDRIVEN StartMeleeAI`（生产入口 R88 起已无此停点）。本刀在测试车道经 `WorldEntryChain::set_ai_script_source` 安装 G12 生产同源供给器，重跑 200 帧四组用例，采集实际线程执行的停点形，重嵌停点表。

## 证据 ID 与资源/REA 依赖（全消费，零新增）

- `docs/evidence/e0330.md`：Q1.2（`CAiPlayer::StartScript@0x6f8a0b00`：`FUN_6f89d6f0` 按名读档链取 {common.j, common.ai, 脚本}→`0x6f7eacd0` 编译→独立 VM→`StartThread(0)`）；Q2.3（`CAiThread::Run@0x6f890960` op_limit 300,000）；增补二 §3.1–3.7（驱动路径续接契约——R90 窗消费）；消费注记二则（R82 驱动直跑／R88 G12 销案：生产供给器=`StoreAiUnitSource`/`ChainAiScriptUnitSource`〔bin `script_bootstrap.rs`〕，`install_and_boot_config_with_ai` 在 config 前装配，审计行 `SCRIPT-AI-SOURCE installed=true`）。
- `docs/evidence/e0130.md`＋`evidence/summaries/e0130-mpq-effective.txt`：生效覆盖序 War3Patch(8)>War3xLocal(3)>War3x(1)>war3(0)——生效脚本文件钉值：common.j=`War3Patch.mpq:166690`（sha256 `9cb04da1…`）、blizzard.j=`War3Patch.mpq:451847`（`d290865b…`）、common.ai=`War3Patch.mpq:98429`（`29f51929…`）、{human,orc,undead,elf}.ai=`War3x.mpq:{22453,23228,23324,24189}`。
- `.zcode/plans/melee-stopmap-20261203.md`（R87）：停点表基线与「派刀输入 1＝AI 三文件单元供给面接线」；复跑方法（STOPMAP_FRAMES/STOPMAP_OUT/双跑字节全等）。
- `.zcode/plans/ai-g12-verify-20261204.md`（R89）：接口信息——`AiScriptUnitSource` 库 trait 测试侧可实现、生产 StoreAiUnitSource 测试不可引→复测刀在 `tests/stopmap/` 复用 `#[path]` 引入（R88 已验证形）；装上后预期表形＝comp 两行消、改现 `CodeRunPending` 类。
- 代码面（接线对象）：`world_entry.rs:625` `set_ai_script_source`（链级保存＋当场绑执行域；`install_script_lane` 重装自动重绑）；`bin/game_client/script_bootstrap.rs` `ChainScriptStore::open`（地图档链首 E-0098＋安装根键降序 E-0044/E-0130）／`StoreAiUnitSource`（Q1.2 三文件序＋`scripts\` 回落 FUN_6f1f0910 同序＋`AiUnitAudit` 审计）。
- 语料：`testdata/WarcraftIIIFrozenThrone`（本机 1.27）；双图同 R87（war3.mpq:(2)BootyBay.w3m／War3x.mpq:(4)LostTemple.w3m）。

## 证据契约（先写后码）

| # | 契约 | 落点 | 验收 |
|---|---|---|---|
| W1 | 供给器＝生产模块同源：`#[path]` 引入 `src/bin/game_client/script_bootstrap.rs`（R88 测试已验证形），`ChainScriptStore::open(语料根, 地图临时盘)`＋`StoreAiUnitSource::new`，移交 `Box` 前留存 `AiUnitAuditLog` | `stopmap/lane.rs` `open()`：`install_script_lane` 成功后、`<init>` 站前 `chain.set_ai_script_source(...)`（G12 生产序＝车道装载遍过后、config 前） | 审计快照逐文件来源＝E-0130 生效表钉值（comp 跑） |
| W2 | 主脚本装配保留 B8 测试车道原样（`EffectiveStore`+`lane::compile`）——有意差异记录在档：主脚本编译供给面沿用 B8 复刻（同 E-0130 覆盖序、单线程 RefCell 形），AI 单元走生产 `ChainScriptStore`+`StoreAiUnitSource`（Mutex 形＋trace 审计）；两者覆盖序一致（地图档链首＋安装根键降序），差异仅在代码路径与审计面 | `stopmap/lane.rs` 模块头＋`open()` 注释 | 入口锚 36 行不破（主文件零改动） |
| W3 | 脚本来源读数：审计快照入 `meta.txt` 键 `ai_unit_audits`（每请求＝`script=名 common.j=档:字节 common.ai=档:字节 脚本=档:字节 words/symbols/unsupported`）；base 场景＝空（电脑门不命中，`StartMeleeAI` 不被调用） | `stopmap/run.rs` meta | comp 跑非空且三文件来源命中生效档 |
| W4 | AI 首跑/挂起/唤醒读数：`ai_drive.notes()`（ThreadStep 处置落账）机械聚合计数入 meta 键 `ai_drive`（`steps=N op_limit=n suspended=n sync_wait=n idle(code)=n resumed(code)=n first=<stage>`）；帧循环逐帧 `last_drive()` 累计 `ai_drive_frames`（units_attached/first_runs/thread_runs/resumes/suspends/wakes——不含 boot 相位首跑，boot 首跑以 notes 面为准） | `stopmap/run.rs` | comp 跑 steps≥1、首步帧=boot:main；base 跑 steps=0 |
| W5 | 停点行机械性：新 ThreadStep/UnitFailed/VmError 注记行沿 `select.rs` 现行规则选行落表（规则归 R90 窗维护）；本刀不改选行规则与归类侧表（`classify.rs` 未收者如实标 `UNCLASSIFIED`） | `stopmap/{report,table}.rs` 不触规则 | 表行均可回指（源,seq） |
| W6 | 跑清单新增「AI 供给面审计／驱动步数」列（渲染 meta 键 `ai_unit_audits`／`ai_drive`） | `stopmap/table.rs` §0 | 表机械重嵌任务记录 |

## 预期读数（动手前钉）

- base 两图：停点行维持 0（供给器装上但 `StartMeleeAI` 不被调用；`ai_unit_audits` 空、`ai_drive` steps=0）。
- comp 两图（R90 在途混合基线上）：`ScriptSourceUnavailable` 与 `A-UNDRIVEN` 消失；出现 ThreadStep 处置行（首步=boot:main；具体形〔OpLimitYield／Suspended／续跑〕以 R90 在途实况为准，如实记录不外推）。若 R90 在途编译不过或行为面未闭合，则本刀 200 帧读数在 R90 合入后的同一已提交基线补跑（验收 2 口径）。
- 24000 帧双跑字节全等与独立重数＝既有纪律照守。

## 实施记录（2026-12-04）

- 接线落地＝提交 `80c935e4`（基 `4cd45434`；6 文件＝tests/stopmap/{lane,run,report,table,check}.rs＋本记录）。套件主文件与独立重数脚本零改动；入口锚 36 行全对上（锚测试绿）。
- 跨窗接缝两处（本窗补，均一行级）：
  1. `check.rs` family 门补第六值「已实现」——R90 在途 select.rs 为 ThreadStep 处置行引入的新 family，R87 门只收五值（check.rs 无在途认领，STOPMAP-W 已收班）；
  2. `report.rs` A-UNDRIVEN 门改判据——旧口径「全程 ops_used==0」在 R90 线程记账下失效（ops 每步重置：真跑线程 ops_used 恒 0 而 runs≥1；首跑实测在行，原门照样触发且拒因「全程全部线程 ops_used==0」与同行 detail 列 ops=23798 自相矛盾＝假读数）。改「全程全部线程 runs==0（从未被驱动）」——旧基线（未驱动 runs=0）判据等价，新基线真跑即闭。**未决项（归 R90 窗）**：select.rs 模块头 A-UNDRIVEN 规则描述行仍写「ops_used==0」，与本门新判据不一致，归其文件面同步。

## 基线一读数（2026-12-04；混合基线＝HEAD `4cd45434`＋R90 在途未合入改动＋本刀 `80c935e4`；不构成提交态验证）

落盘：`.local/stopmap-g12-rewire-20261204/short/short/`（套件 4/4：锚＋合成＋短窗＋长跑门早退；独立重数 `e0269-stopmap-recount.py` ALL OK）。

| 跑 | 停点行 | 形 | AI 供给审计（E-0130 生效表核对） | ai_drive | AI 末态签名要点 |
|---|---|---|---|---|---|
| booty_base | 0 | — | none（无 AI 单元请求） | steps=0 | 无 AI 玩家 |
| booty_comp | 16 | 全 D-NOTE ThreadStep | orc.ai: common.j=War3Patch.mpq:166690／common.ai=War3Patch.mpq:98429／scripts\orc.ai=War3x.mpq:23228 words=23980 symbols=1486 unsupported=1081 | steps=16 op_limit=0 suspended=5 sync_wait=0 resumed(11x code3) first=boot:main(code=3) | 5 线程（main＋4 子）runs≥1、last_exit 全 3（1 例 5）＝Sleep 挂起族；harvest=1 |
| lt_base | 0 | — | none | steps=0 | 无 AI 玩家 |
| lt_comp | 16 | 同 booty_comp | 同上 | 同上 | 同上 |

- **原两停点双消**：`D-NOTE ScriptSourceUnavailable{slot:1}` 与 `A-UNDRIVEN StartMeleeAI` 均 0 行（comp）。
- **AI 首跑**＝boot:main（main 内 StartMeleeAI→线程 0 首跑）返回码 3（Sleep 挂起 0.1s）→`ScheduleTimer(&[thread+0x28])`；**挂起 5 次**（线程 0 一次 0.1s＋子线程 1..4 各 Sleep 3.0/2.0/1.0/1.0s）→ **GameTick 唤醒续跑 11 次**（帧 3/43/83/123/163，窗口帧率 25ms/帧＝0.1s≈4 帧、1s≈40 帧，与排程秒数逐项对上）。
- 新增读数面：trigger journal comp 多 11 条（booty 1873→1884／lt 1929→1940——AI 执行期触发器事件，机械事实）；audit unsupported=1081＝AI 三文件编译期声明式记录计数（审计字段，不入停点表）。
- 基线一不跑 24000 长跑（验收 2＝合入后同一已提交基线补跑 200＋24000 双档）。

## 后续（等待外部合入）

- **推送门**：`80c935e4` 的 run.rs 匹配 `DriveNote::ThreadStep`——该变体属 R90 在途未合入的生产改动（`4cd45434` 基点的 DriveNote 是 {ScriptSourceUnavailable, UnitFailed, VmError, CodeRunPending, TimerReschedulePending, TimerRestartPending} 六变体，无 ThreadStep）。本机共享主目录工作树编译无碍（混合树全目标 0 error 已证）；**R90 落库前不推送**——否则他机在中间提交上全量门红本套件。收班推送前必核 R90 已入库。（收班核：R90=`b0b7037d`+`aedd92ca`、R91=`b9335194` 均已入库，门清，本窗随收班推送。）
- R90（AI 续跑）与 JASS 整数→real 修正（编译器窗）合入后：以同一已提交基线隔离树补跑 200＋24000 双档（STOPMAP_FRAMES=24000 双跑 stops.tsv 字节全等＋独立重数），读数标提交号；重嵌共享停点表（`.zcode/plans/melee-stopmap-20261203.md` 两对标记，归 STOPMAP 复测刀＝本窗；从彼时 HEAD 构造增量）。

## 基线二读数（2026-12-04；已提交基线＝隔离树 `git archive b9335194`〔含本窗接线 `80c935e4`＋R90 AI 续跑＋R91 real←int 修正〕；testdata Junction 指主目录安装源、独立 target、预热 `--no-run` 收敛后跑）

落盘：`.local/stopmap-g12-rewire-20261204/out/{short,long,long-again}/`；日志 `run_short_b2.log`／`run_long_b2.log`；重数 `recount_short.log`／`recount_long.log`／`recount long-again`（均 ALL OK）。

- 套件 4/4（短窗 1.39s）＋长跑 exit 0（156.19s，含双跑）。**R91 对拍预期逐项命中**：读数异常 6 行/跑→**0**（4 键 24 行清零）；subnormal due 0 行；`due=120.0` 补货定时器首现帧=**4799**（R87＝帧 0 即误 fire；预期≈4800）。
- 短窗 200 帧：base 两图 0 停点行；comp 两图 16 行全 D-NOTE ThreadStep（首跑 boot:main code=3 Sleep 挂起 0.1s→5 挂起＋11 次 GameTick 唤醒续跑；5 线程；末态 harvest=1）——与基线一（混合树）**stops.tsv 逐跑字节全等**（`62cf4bbc…`/`2752ce65…`；base 同空表哈希）＝混合树在途态与落库态行为一致的交叉核对。
- 长跑 24000 帧：booty_comp **1508** 行／lt_comp **1509** 行（全 D-NOTE ThreadStep：5 Suspended＋1503/1504 Resumed code3——AI 全程 10 分钟窗口真跑；0 op_limit＝`Sleep` 挂起形态主导）；base 两图 0 行。双跑确定性 4/4 `stops.tsv` 字节全等（长跑哈希 `101dd500…`／`e3a800d7…`）。
- 跨基线读数变化（R91 下游，机械事实）：trigger journal 大幅收缩——R87 基线 `Family1Armed.due`＝120 亚常规（≈1.68e-43）致族 1 定时器当帧误 fire＋反复重排，现 `due=120.0f` 装一次、帧 4799 才 fire：短窗 base trigger 1873→**672**、comp 1884→**683**（lt 1929→**739**）；长跑 comp trigger=73610。
- 脚本来源审计（comp 四跑同）：orc.ai 三文件＝War3Patch.mpq:166690／War3Patch.mpq:98429／War3x.mpq scripts\orc.ai:23228 words=23980 symbols=1486 unsupported=1081——E-0130 生效表逐字节命中。

## 收尾记录（2026-12-04）

- 文档增量（均从当时 HEAD 构造）：本记录；`.zcode/plans/melee-stopmap-20261203.md` 两对标记重嵌（splice 副本＝`.local/stopmap-g12-rewire-20261204/scratch/splice_stopmap.py`，引言行标注重嵌基线；R87 正文为历史记录原样保留）；对局台账 R92 节（末节追加）；`docs/TRACKS.md` 台账末节索引对局行（R92 前缀）。零新 E-ID、零 EVIDENCE 索引行改动（本窗零取证零消费登记面变化——接线与复测都是既有证据面的测试消费）。
- 隔离树 `.local/stopmap-g12-rewire-20261204/iso/`：收班先删 Junction（主目录 testdata 完好）再拆树；保留件＝`out/`（基线二三档全套产物）＋`run_short_b2.log`／`run_long_b2.log`／`recount_*.log`＋两份 commit-msg 样本＋splice 副本；基线一产物 `short/` 同目录保留。
- 推送：R90/R91 已入库、推送门清，随收班推 `199be47c..HEAD`；推后 `git ls-remote origin main` 核同哈希。

## 写入文件

- `crates/war3/tests/stopmap/lane.rs`（#[path] 引入＋open() 装供给器＋Opened/Err 带 AiUnitAuditLog＋差异注释）
- `crates/war3/tests/stopmap/run.rs`（消费新返回形＋meta 三键＋drive 聚合）
- `crates/war3/tests/stopmap/table.rs`（§0 跑清单加一列）
- `crates/war3/tests/stopmap/report.rs`（如零改动则不动）
- 本任务记录；`.local/stopmap-g12-rewire-20261204/`（落盘与日志）

## 未决项（开工登记）

- R90 在途（AI 续跑）未合入时，本刀 200 帧读数＝混合基线读数，按实际基线注明；正式双档读数（200＋24000）在 R90 与 JASS 整数修正合入后的同一已提交基线补跑。
- `classify.rs` 归类侧表未收的新 ThreadStep 行＝UNCLASSIFIED，归后续停点归类窗（本刀不越界）。
