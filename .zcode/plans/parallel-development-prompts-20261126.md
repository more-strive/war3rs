# 后续并行开发提示词（2026-11-26）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。快照 HEAD=`16abe04f`（=origin/main，2026-11-26 10:00 核）；启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。前次同题=`parallel-development-prompts-20261117.md`（其中 A–I 九窗的产物均已落库，本文不重复派）。

## 派工前须知（本节不贴给窗口）

- **需要用户先定的三件事**
  1. W1 的运行期臂：是否批准本机启动 War3.exe 1 次、零按键（口径=AGENTS.md 2026-11-13 15:58 令）。批准就在 W1 任务书末尾加一行「批准运行期臂」；不批准则 W1 只走静态通道，W5 的加色件修正要等补证。
  2. REA 共享桥：2026-11-26 10:00 本机桥是冷的（驱动进程不在、无 Ghidra/java 进程）。W1 的静态臂、W3、W4 都要投 job——请在普通终端跑 `node D:/tools/rea-snapshots/rea-job.mjs --warm`（约 10 分钟），或让窗口等桥热。
  3. 对局态运行期探针（运动 cell 六锚，`runtime-probe-batch-request-20261125.md` 批次 B）本轮不派：第 49 轮 A3 已证离屏窗口下脚本导航进不了对局，要在「窗口在屏授权／他机／纯静态」里选一个；W4 先走纯静态路线。
- **顺序**：W0 先派先收（纯文档，约一小时，它重写 TRACKS 索引，避免与别窗的行改动对撞）。W1、W2、W3、W4 四窗并行，代码与证据文件面互不重叠；共享的只有 EVIDENCE.md、TRACKS.md 和各自台账。W5、W6、W7 等各自前置收口后再派。
- **本机未提交项**：`.cargo/config.toml` 的 `target-dir` 钉定 6 行已删但未提交（用户 2026-11-26 上午完成 `target2`→`target` 改名），不属于任何窗口的任务面，由用户指定谁来提交。迁移确认单 `docs/BUILD_TARGET_DIR.md` 未入库，派工时已不在工作树。
- **验证基线**（HEAD `16abe04f`，本机 2026-11-26 实跑）：`./war3rs.ps1 test` EXIT=0，291 块 2942 passed／0 failed／0 ignored；`./war3rs.ps1 build` EXIT=0。日志 `.local/progress-assessment-20261126/`。

## 每个窗口先贴这段公共提示词

```text
在 war3rs 仓库（d:\code\GameCode\war3rs，分支 main）执行本窗口任务，不要只给计划。先读 AGENTS.md、docs/PROJECT.md、docs/EVIDENCE.md、docs/TRACKS.md、docs/COLLABORATION.md 和任务指向的证据详情档、台账末节与任务记录；核对目标 War3.exe（sha256 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2）与 Game.dll（sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a，testdata\WarcraftIIIFrozenThrone\ 下）。以最新 HEAD、证据详情和实际源码为准；本任务书、README、TRACKS 快照和旧任务记录里的状态都可能过时（TRACKS「台账末节索引」没跟上台账），冲突时以证据档、台账末节和 git log 为准，并在任务记录里注明。

开工：git fetch 后记下 HEAD；git status 里归属不明的改动一律当他窗在途，不碰。按任务段给的文件名在 .zcode/plans/ 新建本窗任务记录，写目标、证据 ID、资源/REA 依赖、未决项、实现范围、验证结果，并在所用证据详情档的认领块登记本窗范围与文件面。

查库先行：按地址、函数名、子系统关键词检索 docs/evidence/ 全文与 evidence/summaries/，命中就引用既有 E-ID 与在库 raw，不重复取证；只有空洞才投 job。先补已有 E-ID 的增补节，独立新面才核号登记。

取证与写码分窗：取证窗只铺任务指定的子系统面，不写行为代码；写码窗只消费已登记且分支闭合的证据，不投 REA job。证据不闭合或互相冲突就标阻塞，登记具体地址与所需输入输出，继续做能独立完成的已证部分；没有可写范围时交付缺口清单，不猜测填补。未知保留 Pending/Unsupported，不以成功返回、合成输入或测试通过宣称原版功能完成。

REA 只走共享桥：node D:/tools/rea-snapshots/rea-job.mjs --status 判活。桥冷时先报给用户，由用户决定谁预热（--warm 约 10 分钟，沙箱 agent 里发起可能被回收）；不要 --stop，不要另开冷桥，等桥的时间先做查库与零桥字节直读。job 小而准，一个 job 打包批量；解析 content[].text 的 JSON 与 normalized_result，空结果、isError、反编译失败都算未取得证据。xrefs 与 procedure_callers 在本镜像会返回假阴性：负结论必须两个独立通道都成立才登记；先读 asm 再读伪码。raw、job、parser、summary 入 evidence/，摘要双跑同哈希。

本机不启动 War3.exe、不 attach（任务段明示运行期臂且用户已批准时除外）；不使用视觉模型、OCR、图像生成或截图观感推断，像素只做确定性数值统计。

源码与构建：直接在主目录开发，不建 worktree；构建目录就是 target/。工具链在 D:\c-migrated；cargo 不在 PATH 时命令前带 $env:CARGO_HOME='D:\c-migrated\.cargo'; $env:RUSTUP_HOME='D:\c-migrated\.rustup'; $env:PATH="D:\c-migrated\.cargo\bin;$env:PATH"。Rust 源码以及含转义、中文、长哈希的内容用 Write/Edit 工具写，不用 heredoc 或 python 字符串拼接。链接报 LNK1104 是杀软占住新建的 exe：用 cargo test --workspace --no-run 反复到零错再跑全量门。模块职责与文件体量按 PROJECT.md：已超 1000 行的非表文件，新增代码优先落新子模块。

提交：主目录 Git 操作前先 python -I scripts/window_stage.py sentinel --fix。只提交本窗文件，用 python -I scripts/window_stage.py commit -F <消息文件> <文件...>；禁止 git add -A、git add . 和裸 git commit。EVIDENCE.md、TRACKS.md、台账这类共享文档，提交内容从 git show HEAD:path 出发只加本窗增量（脚本的「路径=blob文件」参数）。提交后 git show --stat 核清单，并确认没有回退他窗已入库的行——2026-11-25 的 16abe04f 用旧基工作树提交，回退了 E-0008 行的第 50 轮 token。文档提交前把行尾归一成 LF。验证绿后提交并 push；push 被拒就 fetch 后按纪律重放，不强推。收工即 push，别让别的窗口拿不到你的引用对象。

验证与收尾：随时 cargo check 触及的 crate。最终执行 ./war3rs.ps1 test 与 ./war3rs.ps1 build，日志放 .local/<任务名>-20261126/，如实记录退出码、套件数、passed/failed/ignored、feature 与 skip 边界（基线：HEAD 16abe04f 本机 291 块 2942/0/0）。他窗在途导致破编译时不代修：等对方收口后在主目录重跑；确需先报数，可用 git archive HEAD 加本窗文件叠加的隔离树（放 .local/ 下，独立构建缓存，testdata 用 Junction），任务记录注明基准。证据索引行守列字数纪律，evidence_index_format 套件须绿。收尾报告写：已完成的分支、实现/证据路径、真实验证结果、未解决问题、后续消费接口、是否改了共享文件。
```

## 第一轮（并行）

### W0：账目窗（纯文档，先派先收）

```text
你是 W0 窗：纯文档账目窗，目标是把导航层追平到 2026-11-26 的事实，让后面的窗口不再被过期索引带偏。零 crates/ 触碰、零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/doc-accounting-20261126.md。每处改动都要能指到证据档、台账末节或 git log；查不到出处的不改，记进任务记录。

撞面：docs/TRACKS.md、docs/EVIDENCE.md（只动点名的行）、.zcode/plans/menu-parity-ledger.md（只追加末节）、.zcode/plans/menu-residual-evidence-20261125.md（只回填「验证结果」）、README.md 与 docs/PROJECT.md（各只改状态行/状态段）、docs/P0_EVIDENCE_GAPS.md。.cargo/config.toml 的未提交改动不是本窗的，不碰。

要做的事：
1. docs/EVIDENCE.md 的 E-0008 行：提交 16abe04f 用旧基工作树提交，把 e82b631e 加进增补列的「w50 boot 直达 MM 消费（A4 运行期）」回退了（git show e82b631e -- docs/EVIDENCE.md 与 git show 16abe04f -- docs/EVIDENCE.md 对比）。按 e82b631e 那一行的原文恢复该 token，其余不动。
2. docs/TRACKS.md「台账末节索引」四行按台账末节重写：菜单=第 50 轮（2026-11-25，boot 直达主菜单消费刀，e82b631e），其后还有「残差·取证窗」（E-0303 增补·模型路径材质注册链＋混合档实参，任务记录 .zcode/plans/menu-residual-evidence-20261125.md，提交 16abe04f，台账未立节）；对局=R32（E-0257 增补六取证班，6f131d72；下一刀=写码 C1..C6）；世界渲染=w43 第①轮（030bc9de；下一刀=取证班：契约 2 两洞＋增补五余项）；音频=轮 12。对局那行现在是 7 格（R31 的文字黏在行尾），按表头 5 列重排。
3. docs/TRACKS.md「轨道总览」与各轨「前沿与下一入口」：TR-GLUE、TR-RENDER、TR-FONT、TR-HARNESS、TR-BATTLE 按台账末节与索引开发列更新。要点：菜单面的当前残差是背景模型加色部件的混合档，不再是天空缺失；TR-FONT 的 E-0294 消费已落（7d7decaf）；TR-BATTLE 的 R32 取证班已落、下一刀=写码；TR-HARNESS 的用户目测以 2026-11-25「与 war3 还是有差距」为准。「待核清单」只删能被 git log 或证据档证明已裁决的行（如 #8 的 E-0294），并在提交信息留记录；开发列回写（#5 各项）只在详情档明写消费落码时才改，拿不准的保留。
4. .zcode/plans/menu-parity-ledger.md 末尾补立一节，记 2026-11-25 的「残差·取证窗」：内容取自 docs/evidence/e0303.md「增补·模型路径材质注册链＋混合档实参」与上述任务记录（消费侧诊断、事实⑦–⑩、未决四项）。节首注明「账目窗代录，事实出处=e0303.md 增补节」。轮号按台账末轮顺延。
5. .zcode/plans/menu-residual-evidence-20261125.md 的「验证结果」还是「（收班回填）」：只回填可证的事实——它新增的 crates/war3/tests/menu_bg_material_table_e0303.rs 两测包含在 HEAD 16abe04f 的全量门里并通过（2026-11-26 本机 291 块 2942/0/0，日志 .local/progress-assessment-20261126/test.log）。注明是账目窗代录，该窗当时自己有没有跑过全量门无从考证。
6. README.md 与 docs/PROJECT.md 的状态行/状态段：日期由 2026-11-23 改为 2026-11-26，菜单像素面一段更新到第 50 轮与用户 2026-11-25 目测。「没有任何功能面通过原版一致性验收」这句不动，不加任何完成度百分比。
7. docs/P0_EVIDENCE_GAPS.md 余项表里与索引开发列不一致的条目（E-0241/0242/0245/0294/0301 等）逐条对索引与详情档核改；核不动的保留并记入任务记录。
8. git worktree list 里 w45、w46 两条若仍标 prunable，执行 git worktree prune（只清失效登记，不碰任何目录）。

验证：cargo test -p war3 --test evidence_index_format 须全绿；纯文档改动不要求全量门，任务记录如实写明只跑了这一套件。
```

### W1：菜单像素面·取证小批（E-0303 余洞）

```text
你是 W1 窗：纯取证。目标是把「菜单背景模型加色部件的设备混合档与层 alpha」这两处没被直接观测的事实闭掉，交给写码窗修混合管线。零行为代码，不触 crates/war3/src。任务记录=.zcode/plans/menu-matfmt-evidence-20261126.md。

先读：docs/evidence/e0303.md 全文（重点=「落码契约」、事实⑦–⑩、「对落码契约的影响」、「增补·第 49 轮运行期探针班」）；.zcode/plans/menu-residual-evidence-20261125.md（消费侧诊断与未决四项）；evidence/summaries/e0303-model-matreg.txt；evidence/experiments/e0303-runtime-probe.md 与 menu49-runtime-probe.md；菜单台账第 44–50 轮；docs/evidence/e0234.md（六档混合表对与 alpha ref 表）；docs/evidence/e0290.md。

背景（已证，不要重证）：菜单背景模型 MainMenu3D_exp.mdx 的 18 个部件里，加色 5 件 gs6/gs7/gs8/gs12/gs13 的层 filter_mode=3、层 alpha=0.72/0.23/0.35/0.55/0.39；非加色 13 件的设备混合档 fmt=层 filter_mode（运行期 Title、MM 两相位各证一次）。我方现行管线把 filter_mode 剥掉 bit0 再查六档表（crates/war3/src/render/model3d.rs 约 818 行），于是 filter 1 的件被画成不透明、filter 3 的件被画成 alpha 混合——加色件成了一片暗斑盖在天穹上。这是用户 2026-11-25 目测「与 war3 还是有差距」的主要缺口。

要闭的三问：
Q1 加色 5 件的设备混合档实值：槽带条目 +0x18（=趟记录 +0x00）是不是 3；对应 E-0234 六档表第 3 档的混合对与 alpha ref。
Q2 层 alpha 怎么进色基条目 +0xc（基 alpha）：哪个体在装载或实例化时把 MDX 层 alpha 写进去；非加色件的 1.0 是不是同一写方的缺省。
Q3 槽带条目 +0x04 旗标的建后写站（模型路径创建时恒 0，运行期 gs9/gs15 读得 16=材质 shading_flags）及其在设备侧的消费。
顺带：事实⑨ 留下的「逐层 filter_mode→条目 +0x18 的写入点」——两直接调用点的 fmt 是常量 3，而运行期非加色件是 0/1，说明另有改写或另有间接入口。

通道（按序，闭了就停）：
(a) 静态：热桥反编译 FUN_6f6a5310、FUN_6f6bd6f0 及其上游；迭代器 FUN_6f1333f0 的另外 4 个调用点（0x6f12aac1／0x6f186158／0x6f6ece93＋尾跳 0x6f18548b）各自传的回调；材质注册带里条目 +0x18 的写站；MDX 装载带（E-0235 ak、E-0302 提到的 0x6f785xxx）里层 alpha 的写方。先查库，确认没取过的体才投 job。
(b) 运行期臂：只有用户在本任务书里写明「批准运行期臂」才做。口径=AGENTS.md 2026-11-13 15:58 令：窗口模式、窗口移出全部显示器可视范围、只读原语（Toolhelp／OpenProcess(VM_READ|QUERY)／ReadProcessMemory），零注入零写零终止，收进程用外部 taskkill；探针与启动器源码留外部工作区（D:/tools/e0303-probe、D:/tools/war3-runtime-ws），不入仓。规模=启动 1 次、零按键、驻留约 2–3 分钟；注册表 InstallPath 开跑前记录、跑后复核同值。注意加色 5 件不在 fmt∈{0,1} 的 q1 记录带采样域里（第 47、49 轮都因此漏采）：第 47 轮那套「q1 记录带顺链」的读法读不到它们，要改走节点图或渲染对象 +0x30 材质句柄数组直读（事实⑨），先用少量样本验证读法再正式采样。机械观察摘录入 evidence/experiments/。
没获批准、静态又闭不了，就按未决交付，写清缺的是哪个体的哪一处。

产出：e0303.md 新增补节（事实从⑪起）、落码契约第 4 条的定稿版与新增条目（加色档、层 alpha→基 alpha、+0x04 旗标）、未决项；摘要入 evidence/summaries/ 并双跑同哈希；raw、job、parser 入 evidence/；docs/EVIDENCE.md 的 E-0303 行只改开发/增补列 token（守列字数纪律）；菜单台账追加本轮（轮号按末轮顺延）；docs/TRACKS.md 的 TR-RENDER 可写刀行留一处指针。

红线：不把观测表当规则——规则要么有写方体级，要么有直读实值；桥工具的负结论须两个独立通道；Title 装配、Logo、Options 面板都不在本窗。

交付给写码窗：一节「可直接落码」清单——每个部件的 fmt 来源规则、加色档的混合对与 alpha ref、基 alpha 的来源与施加位置、+0x04 旗标的含义，逐条带地址或实值出处；仍未闭的单独列出。
```

### W2：对局线·写码 R33（E-0257 增补六 C1..C6）

```text
你是 W2 窗：纯消费写码，对局线 R33——消费 docs/evidence/e0257.md「增补六」末尾的「落码契约 C1..C6」。零 REA job。任务记录=.zcode/plans/battle-r33-atk-ev-consume-20261126.md。

先读：e0257.md 增补六全节（事实A–E、余量面、沿留、落码契约）与消费注记七（R31）；evidence/summaries/e0257r32-atk-ev.txt；对局台账 R30–R32；现行 crates/war3/src/world_runtime/ 下的 attack_chain.rs、attack_gate_hosts.rs、attack_gate_tail.rs、attack_exec.rs；测试 attack_chain_e0257_e0247.rs、attack_gate_e0257.rs 及其中的 x86emu_r31 oracle；.local/r32-atk-ev-20261125/tailsim_r32.py（栈对位的 n 扫描）。

以增补六为准、以 asm 为权威，逐体回读 raw 再落码；摘要里的「自足」声明不直接采信。R31 有两处判读已被 R32 翻案：发布体清 6 参不是 5 参，r1 驻栈；R29 的「{this,r2} 压栈」同改。

落码范围：
C1 槽族转录（CAbilityAttack 的 vt+0x2d0／0x2cc／0x2c4／0x2c8）：attacktype 直读、三张 rangeMissile 表的查表/写出与缺省臂；RET n 以 asm 直读为准。
C2 发布体六参对位：EffectPublishInputs 改真算 {owner, owner, B1, A1, r2, r1}，publish_bounce 的显式四字撤销，journal 行补写回值；oracle 的栈平衡断言改成「RET 0x18 清 6 参」。
C3 门宿主被调真算候选：'item'／'AInv' 常量体、find_ability_6f46f440（快表五槽＋链遍历，walker 复用既有转录）、record_contains_6f52b590、is_derived_6f02fbf0。FUN_6f1c3330／6f23de10 体不在库，这两层转发读数维持显式，不转录。
C4 位组装三点补真算（byte[+0x33] 两支、[+0x248] 低字节三位、[+0x24c] 整字）与非自目标支 vt+0x114／vt+0x13c（类型已知为 CUnit／CWidget 时真算，其他类显式）。
C5 测试向量按契约给的形状铺；期望值由 raw asm 机械转录直算，不手算。
C6 命名勘正随刀改（FN_FIND_ABILITY／FN_FOURCC_AINV／FN_FOURCC_ITEM 等）。

文件面：attack_chain.rs 已 2061 行、attack_chain_e0257_e0247.rs 已 3762 行——本刀新增的槽族、查表、物品栏查询函数落新子模块，新测试落独立文件，原文件只留调用点与必要改动；不借机重构既有代码。

验证：定向套件（attack_chain_e0257_e0247、attack_gate_e0257、melee_parity_e2e_b8 等）＋全量 ./war3rs.ps1 test 与 build。账目：e0257.md 消费注记八、EVIDENCE 的 E-0257 行开发列、对局台账 R33、TRACKS 的 TR-BATTLE 已落码/前沿行。
```

### W3：世界渲染线·取证 w44（E-0300 契约 2 两洞＋增补五余项）

```text
你是 W3 窗：纯取证，世界渲染线的下一批取证班。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/worldrender-w44-evidence-20261126.md。

先读：docs/evidence/e0300.md 全文（重点=「增补五」「第二批消费契约」「仍未闭的面」「消费注记四」及其三条勘误候选与新增未决）；世界渲染台账 w41 第 8 轮到 w43 第①轮；.zcode/plans/worldrender-w43a-20261125.md。

背景：w43① 落了第二批消费契约的 1/3/4/5，契约 2（CliffWaterNibbleRebuild）因为读法对不上 asm 停了下来。一是列映射方向与契约文字相反——FUN_6f6c8280、FUN_6f7190b0、CCliffDB 名表、三图 w3e ref_ids 四处互证为「+0x1c=groundTile、+0x20=upperTile」；二是行 +0x24 的组合路径依赖 FUN_6f17c1a0／FUN_6f6deb20，两体不在库。你是 E-0300 归属侧的取证窗，这两件事归你回写与补证。

目标（按价值序）：
① 契约 2 收口：补取 FUN_6f17c1a0、FUN_6f6deb20（先查库）；把消费注记四的三条勘误候选（列映射正读法、byte9 字面角型作废、'H' 高度站第三参 PUSH 0）在 e0300.md 增补节里裁定并回写；给出 CliffWaterNibbleRebuild 的定稿落码契约。
② 增补五「仍未闭的面」六向量：层表 ctx+0x310 装载写方（反查 ctx+0x964/968/96c 置位方与 FUN_6f72ee70 上游）；TerrainModel+0x78 写方；Storm MDL 文件体解析核 FUN_6f749130（cliff/水面带绘制的前置，六项里优先）；b08 读者 FUN_6f0c44a0；FUN_6f6fe930 出参数值命名；ctx+4/+8 附加层数组装载写方。另加 w43① 新登的 ctx+0x988 层号上限写方。
③ 若 FUN_6f749130 这一族取全：给出 cliff 带／水面带的落码契约（文件体字段→模型对象→绘制形），写明还缺哪一段。

方法：共享桥投 job，小而准，查库确认空洞才投；桥冷时先用零桥脚本（evidence/parsers/zero_disasm_site.py、zero_scan_callers.py）做字节级定位，把要投的体攒成批。raw、job、parser、summary 入 evidence/，摘要双跑同哈希；判读先过 asm 再读伪码；每条结论标注适用范围。

产出：e0300.md 增补节（勘正＋新事实＋定稿契约＋未决）；EVIDENCE 的 E-0300 行 token；世界渲染台账新一轮（轮号按末节顺延）；TRACKS 的 TR-RENDER 待取证/可写刀行。

交付给写码窗：契约 2 定稿版；cliff/水面带契约（若解锁）；仍未闭的清单及各自下一向量。
```

### W4：对局主线·取证（运动执行的剩余静态面）

```text
你是 W4 窗：纯取证，对局主线——把「单位按命令持续移动」还差的几块静态证据补齐。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/battle-motion-static-evidence-20261126.md。

先读：docs/evidence/e0250.md 全文（主班、增补一至三、三节消费注记）；docs/evidence/e0284.md（运动链 G 清单，增补二=十二项终态）；.zcode/plans/ev-movexec-consume-e0250-20261117.md、ev-motionchain-e0250-20261118.md；.zcode/plans/runtime-probe-batch-request-20261125.md 的批次 B；现行 crates/war3/src/world_runtime/motion_exec.rs 与 motion_chain.rs 的模块头「未闭边界」；对局台账里运动相关的收班节。

现状：执行核、泵、延迟体、装载 setup 都已转录并接线（motion_chain_e0250、motion_g_e0284 绿），但两样东西还靠显式供给或没落到体级：
(1) 六个 BSS 运行期 cell：DAT_6fbb81d4（零元）、DAT_6fbc6a48（步进门 2 乘子）、DAT_6fbc6a4c（尾乘窗）、DAT_6fbb81d8（夹取减数）、DAT_6fbb82d4（泵步长）、DAT_6fbb8238（地图域钳制界）。磁盘镜像为零，现行由 MotionCells 显式供给，缺省 0 只是构造便利。
(2) 到期派发目标：FUN_6f037190 对 [obj vt+0x48] 的调用体没取（obj=队节点 +0x18 的运动组件），现行 dispatch_outcome 只建模派发门。

目标（按价值序）：
① 六个 cell 的写站：对每个地址做全 .text 的 disp32 扫描（可参照 evidence/parsers 里现成的零桥扫描脚本），命中逐体定性出写站（初始化器／配置装载），体级反编译给出真值或取值来源。写站定不到就如实登记「只能运行期读」，并写清探针要读的地址与采样时机。
② 派发目标体：钉运动组件自身的 vtable 与 vt+0x48 的体级。在档线索有两条，先核它们是不是同一个对象：延迟对象的 vtable 表窗 0x6f9ebe70..0x6f9ebf18（槽 0x6f9ebf08=FUN_6f6b2480，类名未钉，E-0250 事实Q／E-0284 G8）与队节点类 NIpse::CSiRequest<CPrBehavior,J>（池 TD 串直读，entry+0x18=comp）。
③ 模块头「未闭边界」其余各项：角度主臂（FUN_6f1b6f70 门后 FUN_6f052db0）、FLT_MAX 三连（FUN_6f10c690／6f11f460／6f11f480）、ce30 增量写第二原语、预步 callee（FUN_6f11e060／6f1203a0）、重插臂 FUN_6f036530、堆弹核 FUN_6f0321e0 与 sift-up FUN_6f032700、三 walker（0325c0／032600／0325e0）与 FUN_6f036fb0 的体级同一性、prov+0x70/+0x74 锚与帧的更新写方。先查库，在库的不重取。

产出：e0250.md 增补节＋一节「落码契约」（cell 真值或来源、派发目标体、各未闭边界的处置）；EVIDENCE 的 E-0250 行开发列（顺带把「G1..G12 沿留」改成与 E-0284 增补二一致的现状）；对局台账追加一节；TRACKS 的 TR-BATTLE 待取证②行。

红线：不用「方向×速度×夹取」之类的经验公式补洞；估的值、缺省 0 都不能登记为真值；运行期值与静态值分开写。

撞面：对局线另有写码窗在做攻击域 R33（attack_* 文件与 e0257.md），本窗不碰。对局台账与 TRACKS 的 TR-BATTLE 行是共享面，提交时只带本窗增量。
```

## 第二轮（各自前置收口后派）

### W5：菜单像素面·写码（混合档管线消费刀；前置=W1）

```text
你是 W5 窗：纯消费写码，菜单像素面——把模型部件的混合管线改成按设备混合档 fmt 驱动，消费 E-0303（含模型路径材质注册链增补节的定稿落码契约）。零 REA job、零 War3.exe 启动。前置=W1 取证小批已收口，它的「可直接落码」清单是本刀的输入。任务记录=.zcode/plans/menu-matfmt-consume-<日期>.md。

先读：docs/evidence/e0303.md（落码契约全段与定稿版）；docs/evidence/e0234.md（六档混合表对：SRC 表 DAT_6fb66c30、DST 表 DAT_6fb66c48；alpha ref 表）；docs/evidence/e0290.md；现行 crates/war3/src/render/ 下 model3d.rs（约 811–820 行的剥位管线与 bind group）、device.rs 与 device/submitband.rs 的 blend_pair_e0234／ALPHA_REF_E0234、geoset_anim.rs、drawpass.rs；测试 menu_bg_material_table_e0303.rs、render_e0295.rs、drawpass_e0274.rs、geoset_anim_e0235.rs；菜单台账第 44–50 轮的取帧与读数口径。

落码（只落契约里已闭合的条目）：
① 混合档改 fmt 驱动：非加色件 filter_mode∈{0,1}→fmt 同值（运行期两相位实证）；加色件按 W1 定谳的 fmt 取六档表的混合对与 alpha ref。撤销 filter_mode & !1 这条剥位承载，留一行注记指向 E-0303。逐趟排序路与简路门（fmt<2）按契约核对与现行 q1 消费是否一致。
② 层 alpha→色基条目基 alpha：只在 W1 给出写方时落码；没闭就保留显式输入位并在任务记录列为未决。
③ 槽带条目 +0x04 旗标：同上。
写码前把证据契约和验收输入/预期写进任务记录。

验收（预登记）：合成向量（各 fmt 档→混合对与 alpha ref）；语料锚（18 部件→fmt 表，加色 5 件→对应档）；落码前后同口径取帧的确定性读数对照（上带三格 luma601、中行首格 RGB、全帧均 RGB、bright——口径沿菜单窗既有定义，见台账第 40/44 轮与 progress-assess-round1-20261125.md 的读数表；本机在盘的现成脚本在 .local/menu-gap-20261123/（gapgrid.py 等），缺的按口径重写；不做任何视觉判读），与台账记载的参考图值并列，如实报差距，不为凑数调参数。

验证：定向套件＋全量 ./war3rs.ps1 test 与 build；然后 ./war3rs.ps1 package-milestone 跑两次出新预览包交用户目测（第二跑的 match 只是同一文件的空比对，报告里要写明）。

账目：e0303.md 消费注记（新轮次）、EVIDENCE 的 E-0303 行、菜单台账、TRACKS、README 的菜单像素面一段（只按实测读数改）。
```

### W6：世界渲染线·写码 w44②（前置=W3）

```text
你是 W6 窗：纯消费写码，世界渲染线的写码轮——消费 E-0300 新增补节的定稿契约。零 REA job、零 War3.exe 启动。前置=W3 取证班已收口。任务记录=.zcode/plans/worldrender-w44-consume-<日期>.md。

范围只认 W3 交付的清单：
① CliffWaterNibbleRebuild 按定稿契约落码（列映射按 asm 正读法；行 +0x24 组合路径按补证的两体转录）。
② cliff 带／水面带若已因 Storm MDL 文件体解析核解锁，按契约落文件体解析与绘制形，并接进 game_client 对局入口的 Geoset 主路径；没解锁就不碰，登记阻塞。
先读 e0300.md 的相关节与 w41–w43 的落码（crates/war3/src/render/ 下 terrain_normal.rs、terrain_geoset.rs、terrain_geoset_source.rs）和测试 render_terrain_*.rs，复用既有装配面，不另起第二套数据链。

验收：预期值由探针机械生成（沿 evidence/parsers/e0300-band2-consume-probe.py 的做法）。w41 三图帧哈希与 w43① 的钉值（BootyBay flat 10313、oracle hash 14a5b31f…）除非被本刀证据直接推翻，否则保持；GPU 套件与合帧 oracle 绿。验证=定向＋全量 ./war3rs.ps1 test 与 build。账目=e0300.md 消费注记、EVIDENCE 的 E-0300 行、世界渲染台账、TRACKS 的 TR-RENDER 行。
```

### W7：对局主线·写码（运动执行真值接线；前置=W4）

```text
你是 W7 窗：纯消费写码，对局主线——消费 E-0250 新增补节的落码契约，把运动执行里还靠显式供给或没接到体级的部分接到真值。零 REA job、零 War3.exe 启动。前置=W4 取证窗已收口。任务记录=.zcode/plans/battle-motion-consume-<日期>.md。

范围只认 W4 交付的契约：
① MotionCells 六个 cell 改由 W4 定到的写站真值或来源供给；定不到的保持显式，不填经验值。
② 到期派发目标按取到的 vt+0x48 体转录，替换或补全现行 dispatch_outcome 的门模型。
③ motion_exec.rs 模块头「未闭边界」里 W4 闭掉的项逐项转录，没闭的原样保留。
文件面=crates/war3/src/world_runtime/ 下 motion_exec.rs、motion_chain.rs 及其测试（motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、melee_parity_e2e_b8）。tick_exec.rs、world_entry.rs 的入口段本轮不改；确需接线变更时登记给整合窗。

验收：V-M1..V-M7 既有向量全保持；新增向量覆盖对 cell 真值敏感的分支（零元、步进门、尾乘窗、钳制界）与派发目标各支；melee e2e 用真图跑一条「下令→逐帧位移→到达」的位置链，不直调 apply_step、不手工注入状态。验证=定向＋全量 ./war3rs.ps1 test 与 build。账目=e0250.md 消费注记、EVIDENCE 的 E-0250 行、对局台账、TRACKS 的 TR-BATTLE 行。
```

## 候选池（不同时铺开，按需取用）

- **melee 停点图盘点窗**（只加测试与盘点文档，不改行为代码）。建议在对局主线开下一轮深度取证前先跑一次，把「普通 melee 完整一局」的距离量出来：

  ```text
  你是盘点窗：只加测试与盘点文档，不改行为代码。目标=给「普通 melee 完整一局」量出一份停点图。
  做法：沿 melee_parity_e2e_b8 的正式入口（真图 Booty Bay／Lost Temple），把驱动帧窗从 200 帧延长到数分钟游戏时间，按脚本投递一条人类开局序列（选农民→采金→建建筑→训练→进攻移动）；每个 Pending／Unsupported／结构化拒都从 journal 收集成行。投递需要而证据未闭合的输入面，如实记为「入口不可达」并写明卡在哪，不合成越过。
  产出=.zcode/plans/melee-stopmap-<日期>.md：按「谁最先挡住正常一局」排序的停点表（停点、所在子系统、对应 E-ID 与未决号、缺的是静态证据还是运行期值、下一向量），并回写 docs/matrix.md 第 3 节对应行的未决列。验证=新增测试与全量 ./war3rs.ps1 test。
  ```

- **E-0302 菜单模型动画钟消费刀**（写码；证据静态闭合，索引记「消费待写码」）：落「区间起点＋帧内 mod」的推进公式。与 W5 串行，别同改 render/ 并混淆像素读数的前后对照。
- **生产真完成站**（E-0256 未决③）与 Queue 槽 0x2100001 语义：取证。四体＋桩＋三槽体全链已查且无新向量，开工先查库评估有无新入口，没有就登记。
- **E-0258 采集 UD 侍僧链与未决①–⑦**、**E-0259 迷雾 R-F1/F3/F4 与 GPU 消费**、**E-0261 寻路 N1..N9**、**E-0265 单位态族与场景管线（U-B 余半、U-C）**：各设纯取证窗，登记后再派消费窗。
- **其余轨道的可写刀**（都小，适合填空）：E-0287 三屏 slot55 对表消费；E-0273 余 C 类屏；E-0289 余面（偏好→控件初值写序）；E-0288 趟容器头公式；E-0291 装配；E-0221 余项（Storm!590 哈希核）。
- **其余轨道的待取证**：E-0270 timer 值源（装载器时长写方）；屏 7 两贴图链读缺失成因；Title 装配面（boot 已直达主菜单，优先级下降）；E-0235 A2 残面（挂入站 FUN_6f0cb500、RIBB 0x6f73a830）；E-0279 未决①③④；E-0217 八未决与 E-0294 未决③。
- **AI 脚本域**（common.ai、StartMeleeAI）：matrix 3.3 已立行为待取证。若「普通 melee 完整一局」包含打电脑，这是最大的未开工块；建议先随停点图盘点确认它在正常一局里的位置，再决定何时开。

## 总验收

- 取证窗（W1、W3、W4）交付「可落码分支＋仍阻塞分支」，不堆 raw 数量；每条结论带地址或实值出处。
- 写码窗（W2、W5、W6、W7）交付实际 API、证据向量、行为边界与真实 test/build 输出。
- 总控核对：源数据单一、Pending 没被抹掉、测试输入不靠人工越过入口门、共享文档没有回退他窗的行。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
