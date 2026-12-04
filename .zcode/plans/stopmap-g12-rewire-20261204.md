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

## 写入文件

- `crates/war3/tests/stopmap/lane.rs`（#[path] 引入＋open() 装供给器＋Opened/Err 带 AiUnitAuditLog＋差异注释）
- `crates/war3/tests/stopmap/run.rs`（消费新返回形＋meta 三键＋drive 聚合）
- `crates/war3/tests/stopmap/table.rs`（§0 跑清单加一列）
- `crates/war3/tests/stopmap/report.rs`（如零改动则不动）
- 本任务记录；`.local/stopmap-g12-rewire-20261204/`（落盘与日志）

## 未决项（开工登记）

- R90 在途（AI 续跑）未合入时，本刀 200 帧读数＝混合基线读数，按实际基线注明；正式双档读数（200＋24000）在 R90 与 JASS 整数修正合入后的同一已提交基线补跑。
- `classify.rs` 归类侧表未收的新 ThreadStep 行＝UNCLASSIFIED，归后续停点归类窗（本刀不越界）。
