# DOC-W 文档账目窗：状态陈述对齐 `12a61a17` 实测（2026-12-03）

- 窗口：DOC-W（纯文档，零 `crates/` 改动、零 REA job、零 War3.exe 启动/attach）。
- 任务书：`.zcode/plans/parallel-development-prompts-20261203.md`「DOC-W」节（未入库派工档，是否入库归用户裁决）＋`dispatch-template.md`「窗口公共段」。
- 开工基线：`git fetch` 后 `HEAD = origin/main = 12a61a17`。收班：四个内容提交均已推送——`dffaebb1`（批 A）、`6e32fcfb`（批 B）、`d5ab2fc9`（批 C）、`d61b5a42`（批 D）；本记录随其后的提交入库。
- 目标二进制哈希（开工核对）：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`——均与 `docs/EVIDENCE.md`「基准身份」一致。
- 同批他窗：LAN-PARITY-W（`a0ea9960`、`7d04b9a3`，与本窗目标文件零交集，期间本机 main 快进后在新 HEAD 重建 blob 并复核审计同值）；GREEN-W 在本主目录有未提交在途件（`crates/war3/tests/common/{mod.rs,native_ledger.rs,jass_corpus.rs}`、`crates/war3/tests/jass_tick_exec_e0211_e0231.rs`、`world_entry_script_e0231.rs`、`docs/evidence/e0269.md`、`.zcode/plans/green-world-entry-20261203.md`）——本窗全程未动、未卷入任何提交，涉 E-0269 的读数一律取 HEAD blob。

## 目标

把「状态陈述」类冷文档与索引对齐到 `12a61a17` 实测读数：只改有读数支撑的句子，逐句附来源（提交号／门输出／台账节号）；没有读数的不改。红线＝不改行为结论、不改证据详情档事实正文（只动索引行 token）；共享文档（`EVIDENCE.md`／`TRACKS.md`／`matrix.md`）提交前重取 HEAD，只提交本窗增量，分小批提交。六项清单全部处理：1–4 见批 A／B，6 见批 C，5 见批 D。

## 证据 ID（本窗只引用、不消费、不新登）

本窗零行为码，不消费任何证据契约，故不在证据详情档认领块登记（沿 2026-11-23／11-26 两个文档账目窗先例）。引用的既有证据 ID 与出处见下「读数台账」。

## 资源 / REA 依赖

- 只读：`testdata/WarcraftIIIFrozenThrone/`（审计套件运行时经 `CARGO_MANIFEST_DIR` 自取）；各证据详情档取 `git show HEAD:…`（不读被他窗在途修改的盘面）。
- 零 REA job；未碰共享桥。日志与脚本均在 `.local/doc-status-20261203/`。
- 本窗实跑（工具链 `D:/c-migrated/…/stable`）：
  - `cargo test --workspace --test native_coverage_audit_e0211 -- --nocapture` → `audit.log`（@`12a61a17`，EXIT=0，14 passed）；复核 `audit-a0ea9960.log`（@`a0ea9960`，重编 17.78 s，读数同值）。
  - `cargo test --workspace --test melee_closure_audit_e0269 -- --nocapture` → `melee-audit.log`（EXIT=0，1 passed）。
  - `cargo test --workspace --test evidence_index_format` → `testD.log`（提交前盘面镜像，基 `d5ab2fc9`）与 `testD2.log`（HEAD `d61b5a42`）：均 EXIT=0，5 passed／0 failed。
  - `cargo check --workspace --all-targets` → `check.log`（@`dffaebb1`，EXIT=0，Finished 14.14 s）与 `check2.log`（HEAD `d61b5a42` 主目录，EXIT=0，Finished 0.63 s 热构建）。
- 只读检索脚本（定义即口径，可按同一 HEAD 复现）：`scan_runtime.py`（→ `scan-runtime.log` 12 月、`scan-runtime-1130.log` 11-30）、`classify_dev.py`（→ `classify-dev.log`）、`check_rows.py`（→ `check-rows.log`）、`landing_lines.py`（→ `landing-lines*.log`）、`make_plan.py`（→ `plan_dev.tsv`、`plan_dev_review.txt`）、`screen_side_effect.py`。
- 引用读数（他窗实测，本窗未重跑）：`.local/progress-assessment-20261203/r2b-test-nff.log`（`r2-head.txt`＝`12a61a17`）。

## 读数台账（逐句来源）

| 读数 | 值 | 来源 |
|---|---|---|
| 桥级台账·全表 `NATIVE_TABLE` | 1291 名＝ArmedOk 1199／ArmedReject 52／TableUnsupported 40／NotInTable 0／Panic 0 | 本窗实跑 `audit.log:172` |
| 桥级台账·`common.j` 声明面 | 1160 名＝ArmedOk 1068／ArmedReject 52／TableUnsupported 40 | 本窗实跑 `audit.log:202` |
| TableUnsupported 分族 | 物品 33／地形·可通行·水面 2／其他 5 | `audit.log:177/184/195` |
| AI 两族 | AI 专属 124｜124｜0；AI 入口/难度 6｜6｜0 | `audit.log:174/204` |
| 两本台账之差 | 全表有臂 1251 − `common.j` 有臂 1120 ＝ 131（AI 专属 124＋另 7 名不在 `common.j`） | 同上两行相减 |
| melee 闭包审计 | Armed=116 TableUnsupported=0 NotInTable=0 | 本窗实跑 `melee-audit.log` |
| 族级锁用例 | `native_coverage_audit_e0211.rs` 14 例＝2 例台账＋12 例族级锁；文件头「例外」段只列最早两族（E-0311、E-0319） | 该文件 `#[test]` 清单（行 297–914）＋`audit.log:163–283` |
| melee 审计不锁支持数 | 只断言 NotInTable 为零，其余打印 | `melee_closure_audit_e0269.rs:13–15` 头注与 `:83` 断言 |
| harness 在默认门内 | `crates/war3-recorder/Cargo.toml:16` `war3 = { path = "../war3", features = ["harness"] }`；`crates/war3/src/lib.rs:107` `#[cfg(feature = "harness")] pub mod harness;` | 两处源码 |
| `--workspace` 门 harness 实跑 | lib 886 passed，含 `harness::` 46 条；`harness_consumer_e0107` 5、`harness_e0107` 6、`harness_k2_calibration` 3 | `r2b-test-nff.log` |
| `cargo test -p war3 --lib` | 840 passed（＝886−46） | `review-fix-20261203.md`「验证结果」 |
| 全量门读数（引用） | 357 块 3793 过／3 败／0 忽略 | `r2b-test-nff.log` 机械汇总 |
| 生产真完成站 | E-0256 增补八（R75，`439f2934`）取证闭；PO1 消费落码 `7eaab4ab`（`e0256.md`「消费注记四」） | 提交信息与详情档 |
| 寻路内核 | A\* 四体与 C24..C27（R43）、C28..C32（R55，`06d178cf`）落码；残面＝他机最小 2 项＋静态可选项 | 对局台账 R41–R43、R55；`TRACKS.md` TR-BATTLE |
| AI 脚本域 | E-0330 AI1–AI8 130 名落码（R79，`5acbe048`；两臂勘正 `a927d961`） | `e0330.md`「消费注记」「消费注记补」 |
| AI 线程驱动路径未接线 | `12a61a17` 源码核：`ai_natives/entry.rs:143` `on_thread_timer` 全仓零调用方；`entry.rs:140` 注释「由 tick_exec … 驱动」与事实不符 | `grep` 实测＋`review-fix-20261203.md`「未决」节＋`e0330.md` Q2.3 |
| 12 月运行期／他机观察为零 | 通道一：`6e32fcfb` 已提交文本 334 份（证据 327／台账 4／TRACKS·matrix·gaps），带 `2026-12-0[1-3]` 的行 301 条，同带运行期／他机词 22 条逐处分类＝静态描述、待办、零启动自述或对 11-29 的回指；通道二：`.zcode/plans/*-202612DD.md` 已跟踪 87 份（24／33／30；另未入库 2 份＝本记录与 GREEN-W 在途件）5768 行，提到 `War3.exe` 的 165 行＝110 行带否定标记＋55 行哈希身份核对，执行候选 22 条全为 cargo 测试／Unicorn 执行台／产品预览包目测；同法扫 11-30（证据侧 7 条、任务记录 11 份 13 条候选）同为零 | `scan_runtime.py` → `scan-runtime.log`、`scan-runtime-1130.log` |
| 最近一次原版运行期观察 | 2026-11-29 E-0304 增补四（本机只读探针三跑） | `e0304.md:136/168`；`evidence/experiments/e0304-rt-menu-lights-fog.md` |
| 本机口径入库序 | `db777b40`（11-13 14:16）入「禁止打开」条→`1889d1b8`（16:07）入 15:58 恢复条→`60e568d3`（19:54）登 19:53 条→`f531ffe0`（20:15）撤回 19:53 条并记「运行通道状态令不入 AGENTS，只记助手记忆」 | `git log` 四提交（主题与作者时间已核） |
| 15:58 条在 11-29 被沿用 | 实验档首段「口径＝AGENTS.md 2026-11-13 15:58 用户令…」；`TRACKS.md:140`「运行期只读探针（AGENTS 15:58 口径，三跑…）」 | HEAD blob |
| EVIDENCE 开发列词表 | 未开发／部分（…）／落码待验／已验证／首版交付；「只能引自详情档或增补列已显式记录的落码与消费边，不得推断」 | `docs/EVIDENCE.md:25` |
| 开发列首 token 分布（改前，`d5ab2fc9`，329 行） | 部分 106／已落码 68／已验证 66／未开发 47／落码待验 31／待消费 2／全落码 2／首版交付 1／落码 1／运行通道已闭合可直接复用 1／部分待消费 1／未消费 1／第69轮消费刀落码 1／S1–S16 全落码 1。派工档「已落码 72」＝68＋全落码 2＋落码 1＋第69轮消费刀落码 1；「待消费 3」＝待消费 2＋部分待消费 1 | `classify-dev.log` |
| 「已验证·首版交付 67 行」 | 66 行首 token「已验证」＋1 行「首版交付」，均在词表内 | 同上 |
| 测试读取面 | 只有 `crates/war3/tests/evidence_index_format.rs` 读 `docs/EVIDENCE.md`（表结构／行序／标题 56／状态枚举／日期／开发单段 45／增补单段 50／链接在档／头计数），不锁开发列词表 | `git grep` @HEAD |
| TRACKS 初筛副作用 | 对齐后 28 行新落入兜底筛，筛中行 25→53 | `screen_side_effect.py` |

## 逐句改动（按提交）

行号为提交后该文件行号。

### 批 A `dffaebb1`：`README.md`＋`docs/ARCHITECTURE.md`

| 位置 | 改动 | 来源 |
|---|---|---|
| `README.md:12` | 对局段同步：桥级台账读数（`common.j` 1160＝有臂 1120〔ArmedOk 1068／ArmedReject 52〕／TableUnsupported 40〔物品 33／地形水面 2／其他 5〕）；加 R44–R80 一句与「AI 线程驱动路径产品侧未接线」；过时的「寻路（E-0261 调用面穷尽级负结论）」改「寻路内核已落码（E-0250 增补七／八，R43／R55），残面＝他机 2 项运行期核验与静态可选项」 | `audit.log`；对局台账 R43／R55／R79／R80；`e0250.md`；`review-fix-20261203.md` |
| `README.md:39` | 清单 2：「harness 不在默认验证范围内」不实→改述 feature 统一；读数 lib 886 含 `harness::` 46（`-p war3 --lib` 840），三套件在跑；`fontraster`／`win32`／`harness-render` 仍不在范围 | `war3-recorder/Cargo.toml:16`；`crates/war3/src/lib.rs:107`；`r2b-test-nff.log` |
| `ARCHITECTURE.md:3` | 清单外：文首加注——本窗只把 §1／§5／§7 状态句对齐到 `12a61a17`，其余叙述仍是 2026-11-25 快照 | — |
| `ARCHITECTURE.md:15` | 清单外：§1 依赖钉值改 `wgpu 30.0.2`／`winit 0.30.13`／`pollster 0.4.0`；门禁句改「不覆盖 `win32`、`fontraster`、`harness-render`……`harness` 是例外」 | `crates/war3/Cargo.toml:52–54` |
| `ARCHITECTURE.md:104` | 清单 1：「审计类测试只打印台账、不锁支持数」→ melee 审计不锁支持数（Armed 116／未转录 0）；native 审计 14 例＝2 例台账＋12 例族级锁，并注文件头「例外」段只列两族 | 两审计文件；`audit.log:163–283`；`melee-audit.log` |
| `ARCHITECTURE.md:111` | 清单外：§5 加 harness 门后用例读数句 | `r2b-test-nff.log` |
| `ARCHITECTURE.md:143–146` | 清单 1：§7 自主运动句（R34／R35、R40／R43／R55、残面）；脚本接口面句（有臂 1120／未转录 40／全表 1291＝1199／52／40）；原「生产完成站、寻路未闭合，AI 未开工」拆两条——生产真完成站 PO1 `7eaab4ab`＋寻路内核；AI 脚本域 130 名落码 R79 `5acbe048`、驱动路径零调用方 | `e0256.md` 消费注记四；`e0330.md`；`ai_natives/entry.rs:140–171`；`audit.log` |

### 批 B `6e32fcfb`：`docs/TRACKS.md`＋`docs/matrix.md`

| 位置 | 改动 | 来源 |
|---|---|---|
| `TRACKS.md:44`（清单 3） | TR-BATTLE 行现状格在「全量隔离树 321 块 3233/0/0）」后追加 R44–R80 一句：13 个新 E-ID 取证并消费入桥（各族有臂／未转录数）、E-0328 六族 153 名（141／7／5）、E-0330 AI 两族 130/130（R79 落码 `5acbe048`；台账无 R79 节）、PO1 完成站（`7eaab4ab`）；桥级台账 `12a61a17` 读数；有臂≠行为闭合。前沿格三处过时「下一刀」改实况（PO1 已落码、C28..C32 已落码 R55 `06d178cf`、攻击域沿留已由 R67 闭）；增补 AI 驱动路径未接线→写码窗、U-M18 与物品族余 33 名→取证班。阻塞格补三项 | 对局台账 R44–R80 各节；`audit.log`；`e0256.md`；`e0330.md` |
| `TRACKS.md:242`（清单 3） | TR-BATTLE 前沿句标签改「battle 台账 R80，2026-12-03；读数基 `12a61a17`」，前置 ⓪当前前沿与下一刀；原 ①–⑦ 标为 R43–R50 历史快照、原文不删 | 同上 |
| `matrix.md:305`（清单 4） | AI 脚本域行：锚点 124｜0｜124→124｜124｜0、入口族 6｜3｜3→6｜6｜0；加 130 名入桥与清零锁；状态「契约闭合…待消费窗 AI2-W」→「实现待验（AI1–AI8 已落…）」；未决列改 R72 增补一／R79 落码与「AI 线程驱动路径产品侧未接线」 | `audit.log:174/204`；`e0330.md`；`review-fix-20261203.md` |
| `matrix.md:291`（清单外，同口径） | §3.3 表头口径句：有臂 234／未转录 926→1120／40，并注 2026-11-25 立行时读数 | `audit.log:202` |

### 批 C `d5ab2fc9`：`docs/P0_EVIDENCE_GAPS.md`

| 位置 | 改动 | 来源 |
|---|---|---|
| `P0_EVIDENCE_GAPS.md:208`（清单 6） | 「当前结论」节末追加「2026-12-03 文档账目窗核对」一条：①12 月运行期／他机观察为零（两通道检索口径与读数；他机执行包第 5 项、K2 帧面重采、运动线他机最小 2 项、J6 他机像素对拍仍列待执行）；②本机 War3.exe 口径待用户裁决（`AGENTS.md` 15:58 条与助手记忆／本清单「深夜禁令登记」相抵；入库序；15:58 条 11-29 仍被沿用）。只陈述，不替用户裁决；不改任何 P0 通过判定 | `scan-runtime*.log`；`git log` 四提交；`e0304-rt-menu-lights-fog.md:3`；`TRACKS.md:43/54/173` |

说明：本条读数钉在 `6e32fcfb`（检索时的 HEAD）；开工初稿记的「4 处／89 份／137 处」出自未落盘的临时检索，不可复现，定稿以 `scan_runtime.py` 的 22／87＋2／165／22 为准。

### 批 D `d61b5a42`：`docs/EVIDENCE.md`＋`docs/TRACKS.md`（清单 5）

对齐规则与逐行读数（`check-rows.log`、`landing-lines*.log`、`plan_dev_review.txt`）：

| 规则 | 旧→新 | 行数与范围 | 判据 |
|---|---|---|---|
| R1 | `已落码（X）`→`落码待验（X）` | 63 行：E-0019/0115/0117/0140/0143/0159/0160/0168/0177/0188/0192/0193/0194/0196/0197/0200/0222/0223/0224/0225/0227/0236/0240/0241/0242/0243/0244/0245/0246/0247/0248/0255/0263/0266/0269/0275/0278/0279/0280/0283/0284/0294/0301/0306/0307/0313–0330 | 详情档有消费注记或落码记录；状态列非「已验证」 |
| R2 | `落码（X）`／`全落码（X）`→`落码待验（X）` | E-0206、E-0308、E-0309、E-0310（「全落」移入括注不丢信息） | 同上 |
| R3 | `已落码（X）`→`已验证（X）` | E-0234、E-0305 | 状态列「已验证」且详情档有验证输出明证（`e0234.md` L98／L110／L113 三刀测试计数；`e0305.md` L74 全量门 EXIT=0） |
| R4 | `待消费（X）`／`未消费（X）`→`未开发（X）` | E-0287、E-0288、E-0299 | 详情档无消费记录（`e0287.md` L53「定谳与消费解锁」；`e0299.md` L53「W3 判读承载」在档） |
| R5 | `部分待消费（X）`→`部分（X）` | E-0297 | `e0297.md` L540–548「Logo 落屏消费刀」消费注记（`menu_logo_e0297` 4/4） |
| R6 | 后续段的表外状态 token→`落码待验`；`首版交付；落码（详见档）`→`首版交付（详见档）` | E-0008、E-0086、E-0111、E-0094、E-0129、E-0250（六处）、E-0107 | 各档消费注记（如 `e0111.md` L61、`e0094.md` L61、`e0129.md` L37–39） |

`docs/TRACKS.md` 同批跟上引文（3 行 4 处，只换引号内 token）：L109 E-0287、L139 E-0288「索引『待消费（…）』」→「未开发（…）」；L139 E-0297「索引『待消费』」→「部分」；L160「E-0279/0280/0283 索引开发列均『已落码』」→「落码待验」。

对齐后开发列首 token（329 行）：部分 107／落码待验 98／已验证 68／未开发 50／首版交付 1／表外 6（下列不动行）。

## 未决项

- **R79 无台账节**：对局台账标题自 R78 直接到 R80；`R79` 全文只在 R80 节「开工基 `5acbe048`（R79 提交）」出现一次。AI2-W 的落码事实在提交 `5acbe048` 与 `.zcode/plans/battle-ai-consume-e0330-20261203.md`。本窗不代写台账节（归 AI2-W），仅在 `TRACKS.md`／`README.md` 引用处注明。
- **审计文件头「例外」段滞后**：`native_coverage_audit_e0211.rs` 头注只列两族锁，实际 12 族级锁用例；`crates/` 零改动红线内本窗不改，只在 `ARCHITECTURE.md` 引用处注明。
- **PO1 消费提交无 R 号**：`7eaab4ab`（PROD-ATK-GATH-W）在 R75 与 R76 之间入库、台账无对应节。
- **本机 War3.exe 口径**：`AGENTS.md` 末条（15:58 恢复）与助手记忆（11-13 深夜禁止）相抵——已在 `P0_EVIDENCE_GAPS.md:208` 陈述现状与入库序，待用户裁决；本窗全程零启动。
- **批 D 有意不动的 6 行（判不准）**：
  - E-0218「已落码（定位刀 2c88cf7；基线面 11-14）」：状态列「已验证」、`e0218.md` L70 有 `installroot_e0218` 9 passed，但括注「基线面 11-14」与哈希 `2c88cf7` 在 `e0218.md` 无记录——不满足「全部落点有明证才升已验证」。
  - E-0233「已落码（spritelayers+w30 Logo 链+角层正交）」：状态列「已验证」；spritelayers 14/14（L84）与 Logo 链验收（L131）在档，角层正交消费注记四（L135）只有落码、无验证行。
  - E-0238「已落码（loadsrc::progress+13 项字节锚；帧节拍沿留）」：状态列「已验证」、档题「已验证→已落码」；L51–53 只记测试存在，未记通过输出。
  - E-0267「已落码（检测链+火面）」：`e0267.md` 对「检测链／火面」零落码记录（全文无消费注记、无 `crates/`）——索引声称无详情档背书，请归属窗补消费注记或改索引。
  - E-0228「运行通道已闭合可直接复用（配方在档 e0228.md 事实③）」：格子写的是运行配方而非开发状态（L57「无新落码面」）；词表无对应 token，且「运行通道已闭合」与待裁决的本机口径相关。
  - E-0257：开发格叙事段内的动词「勘正落码」（注记七）不是行级状态 token；同类的 E-0211／E-0235／E-0300 后续叙事段（「…落码」）未动。
- **TRACKS 初筛副作用（只登记，不改规则）**：初筛规则＝开发∈{未开发,部分,落码待验}∧状态含「闭合/已验证/首版交付」判为可写刀。对齐后 28 行新落入该兜底筛——E-0019/0115/0117/0236/0246/0278/0284/0287/0294/0310、E-0313–E-0330（筛中行 25→53）。其中 E-0313–E-0330 多为「契约全落、实现待验」，按规则字面确属「待验」；规则自注「初筛只做兜底、队列以人工判定为准」。是否把「落码待验」移出筛集，归用户／TRACKS 维护窗。
- **同类过时、清单外未动**：
  - `matrix.md` §3.3 物品行仍写 24/63、39 未转录；`native_coverage_audit_e0211` 实测物品 30/63、33（`audit.log:177`）。
  - `P0_EVIDENCE_GAPS.md:204`「有臂 234」是 2026-11-25 带日期的旧注。
  - `TRACKS.md:139`「E-0291 装配（索引『待消费（装配材料齐）』；未决①=…）」——索引 E-0291 现为「部分（刷新序落码 11-28）」且增补列记「12-03 …（未决①闭）」；本窗未动（改它需判 E-0291 的可写刀归属，归菜单轨）。
  - `TRACKS.md:61/68`、`P0_EVIDENCE_GAPS.md:206` 引「已落码」处是带日期的历史叙述，保留。
  - 索引括注里的 commit 短引用在详情档查无对应：E-0159／E-0160 的 `552445f`、E-0029 的 `c7e2891`、E-0092 的 `5886770e`、E-0115 的「E-0137 重钉」（后三行开发 token 在词表内，未动）。
  - E-0188／E-0192／E-0197／E-0200：详情档「索引行迁移」段记「消费窗…落码=已验证（N 测试）」，而状态列为「部分证据」；本窗按保守映射记「落码待验」，未升「已验证」，升不升归归属窗／用户。

## 实现范围

纯文档：`README.md`、`docs/ARCHITECTURE.md`、`docs/TRACKS.md`、`docs/matrix.md`、`docs/P0_EVIDENCE_GAPS.md`、`docs/EVIDENCE.md`（仅索引行开发列 token）六份；零 `crates/`、零证据详情档、零 REA job。共享文档四份（`EVIDENCE.md`／`TRACKS.md`／`matrix.md`／`P0_EVIDENCE_GAPS.md`）均以当前 HEAD blob 为基、恰一次命中增量构造后提交，未卷入他窗在途改动。

## 验证结果

- `cargo test --workspace --test evidence_index_format`（HEAD `d61b5a42`，含批 D 改动）：EXIT=0，5 passed／0 failed（`testD2.log`）。
- `cargo check --workspace --all-targets`：`dffaebb1` EXIT=0（`check.log`，Finished 14.14 s）；HEAD `d61b5a42` 主目录 EXIT=0（`check2.log`，Finished 0.63 s 热构建；工作树含 GREEN-W 在途测试件）。
- 零码证明：本窗四个内容提交 `git show --name-only` 均无 `crates/` 路径（2＋2＋1＋2 个文档文件）。
- 全量门未跑（纯文档窗；聚焦验证口径）。

## 后续消费接口

- 待用户裁决：本机 War3.exe 运行口径（`P0_EVIDENCE_GAPS.md:208` ②）；TRACKS 初筛是否把「落码待验」移出筛集；未入库派工档 `parallel-development-prompts-20261203.md` 是否入库。
- 归归属窗：E-0267 补消费注记或改索引；E-0218／E-0233／E-0238 补验证记录后可把开发列升「已验证」；对局台账补 R79 节；审计文件头「例外」段补齐 12 族；`matrix.md` 物品行与 `TRACKS.md:139` E-0291 括注追平。
- 可复用做法：`EVIDENCE.md` 开发列再出表外 token 时，`classify_dev.py`＋`check_rows.py`＋`make_plan.py`＋`apply_dev_plan.py` 四步可在新 HEAD 重放（计划行与 HEAD 原格逐字断言，非计划行逐字节不变）。
