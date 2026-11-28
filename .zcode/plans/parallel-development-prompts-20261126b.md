# 后续并行开发提示词（2026-11-26 第二批）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。**现行一批=文末「第三批」（快照 HEAD=`ad0a5eae`，2026-11-26 深夜核）。** 第一、二批是同日早先的派工记录（快照 `89722cbd`），其中 M／W／B1／B2 已落地，S／B3／A 未派。

前件=`parallel-development-prompts-20261126.md`（上午批）：W0/W1/W2/W3/W5/W6 均已落地（6c0059bc、b38258d0、4b2165ad、0f28398c+c96f6e8d、89722cbd、6ab5ef93）；**W4（运动执行剩余静态面）未执行**，本批重发为 B1；W7 前置未到。上午批里已过时的三处环境说明（工具链带点路径、`.local/menu-gap-20261123/` 有 gapgrid.py、共享文档统一 LF）本批已改。

## 派工前须知（本节不贴给窗口）

**需要用户先定的三件事**

1. **REA 共享桥是冷的**（2026-11-26 晚 `--status`：驱动未运行、Ghidra 桥冷、队列余 1 项）。B1 取证窗投 job 前要预热：在普通终端跑 `node D:/tools/rea-snapshots/rea-job.mjs --warm`（约 10 分钟），或让 B1 等桥热。队列里那 1 项归属不明，不清、不 `--stop`。
2. **开窗顺序**：M 窗先开。M 的第一步（零码：落码后读数对照+新预览包）要在「HEAD=89722cbd 且 `crates/` 零在途改动」上构建，所以等 M 报告「第一步完成」后，再开 W 与 S；B1 是纯取证零构建，可以和 M 同时开。不想等就让 W、S 的正式验证走隔离树（冷编成本自负，见公共段）。
3. **用户目测**：M 第一步会出新包并报路径。运行 `dist/menu-preview/menu_preview.exe --datadir testdata/WarcraftIIIFrozenThrone` 目测，结论回给菜单线。现在本机 `dist/menu-preview/` 里还是第 44 轮代码的包（manifest 的 source-commit=ef81d3f8），不含第 48 轮静态色施加与第 53 轮混合档／层 alpha 两轮修复；用户 11-25 目测「与 war3 还是有差距」的是第 44/48 轮代码的包，此后没有出过新包。

**并行约束**

- 四窗代码与证据文件面互不重叠（见各窗「文件面」）；共享的只有 `docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` 与各自台账。
- 三个要构建的窗（M、W、S）共用 `target/`：cargo 的构建目录锁让各窗的构建串行，全量门收尾阶段会互相排队，属正常。

**本轮核对时发现的三处账目问题（派工已按正确事实写，回写归各窗）**

1. **E-0300 增补六 Q／增补七与 E-0235 大面积重叠**。增补七称「MDL 族全不在档=真空洞」「文件体读取器=唯一阻塞」，但装载头 `FUN_6f819a80`、分派表 `FUN_6f81b330`、`FUN_6f826800`（TEXS）、`FUN_6f828f30`（MTLS）、`FUN_6f82df10`（GEOS）、`FUN_6f81ab30`（装载仲裁）、`FUN_6f81dd60`（收尾）、`FUN_6f828c60`（LAYS 层体）、`FUN_6f83cf00`（SNEM）在 `docs/evidence/e0235.md` 全部有档，并且已落码在 `crates/war3/src/model.rs`（22 分节全臂，头注即列这些地址）；装载编排体 `FUN_6f748610`（事实⑰，1433B）、装配体 `FUN_6f749c10`（事实⑭，5688B 全尸）、池表 `FUN_6f748c90`（事实⑲⑳）同样早有档，增补五 R 节与增补六 Q 节把它们当新钉面重述了一遍。漏检原因：w44 取证班只查了 REA rawindex，而 E-0235 是零桥 dump 取证，地址不在 rawindex。后果：w44③ 的 7 发 job 多为重复取证；增补七「未决 1..5」按地址核对多数实际已闭（逐条裁定派给 W 窗）。**所以 cliff/水面带不需要新写 MDX 读取器**，`docs/TRACKS.md` 与世界渲染台账里「下一刀=写码窗（cliff 带容器读取器+装配落码）」的表述应改为「复用 `model::parse`，落装载链+装配+绘制」。对账与回写派给 W 窗。
2. **360 归因**：`e0300.md` 增补七「验证」节、世界渲染台账 w44②/w44③、构建坑记忆都把 LNK1104／目录拒绝归因到 360，与用户 2026-11-26 勘正「360 没开，勿再拿 360 归因」冲突。本批提示词不预设归因，只给现象与收敛配方；证据档与台账里那几句的勘正请用户点头后由 E-0300 归属窗顺带做。
3. **验证基线**：HEAD `89722cbd` 本机全量门=293 个结果块、2970 passed／0 failed／0 ignored、零 FAILED、零 LNK1104（第 53 轮日志 `.local/menu-material53/full-test.log`，本窗逐块统计核对）。

## 公共纪律（不贴，在记忆里）

每个窗口共同遵守的公共纪律段（身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）已按用户 2026-11-26 令存为项目记忆 `war3rs-window-common-prompt`，不再逐窗粘贴。下面每个窗口任务段开头都带一句引用，窗口自己去读那条记忆并照做。要改公共段就改记忆那一条（本机路径 `C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md`）。他机没有这条记忆，拿到他机开的窗口仍需贴全文。

## 第一轮（并行；M／W／B1 已于 2026-11-26 晚落地，S 未派）

### M：菜单像素面·写码（先开；第一步零码出包交目测，第二步消费 E-0302 时钟契约）

```text
你是 M 窗：菜单像素面。两步走，第一步是零码的验证与出包，做完先报，再做第二步的写码。零 REA job、零 War3.exe 启动（menu_preview 是我方自产程序，可以运行）。任务记录=.zcode/plans/menu-readout54-e0302-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

先读：.zcode/plans/menu-material53-20261126.md（第 53 轮）；菜单台账第 44、48、51–53 节（.zcode/plans/menu-parity-ledger.md 末尾）；.zcode/plans/progress-assess-round1-20261125.md 的「用户目测」一节（读数表与口径出处）；.zcode/plans/menu-reverify40-20261124.md（gapgrid 取帧口径）；docs/evidence/e0303.md 的「落码契约（第 52 轮定稿）」「可直接落码清单」「未决项」与第 53 轮消费注记；docs/evidence/e0302.md 全文。

## 第一步（零码）：第 53 轮落码后的同口径读数与新预览包

背景：第 53 轮（89722cbd）落了 E-0303 契约 4/7/8（设备混合档 fmt=M(filter_mode)、LAYS 层 alpha 进帧字节、逐部件渲染态旗），定向与全量门都绿，但没有做落码后的同口径读数对照，也没有出新预览包。用户 11-25 目测的是第 44/48 轮代码的包，结论「与 war3 还是有差距」。

前提：构建必须对应「HEAD=89722cbd＋crates/ 零在途改动」。开工时 git status 干净就立刻做；主目录已有他窗在途的 crates/ 改动，就改用隔离树，并在报告里写明。

要做的事：
1. 同口径确定性读数。用 menu_preview 取帧（用法看 crates/war3/src/bin/menu_preview.rs：--headless、--dump-frame、--frames、--ms、--datadir），统计四项：上带三格 luma601、中行首格 RGB、全帧均 RGB、bright。口径定义取自上面两份任务记录；本机在盘的现成脚本只有 .local/menu-reverify40-20261124/gapgrid.py，11-25 的 readout_preview.py 在另一台机器，缺的部分按口径重写，脚本放 .local/<任务名>/。不做任何视觉判读。取帧比例沿既有口径，不改。
2. 与记载值并列成表，如实报差距，不为凑数调参数。对照值（progress-assess-round1-20261125.md）——第 44/48 轮代码包：上带 71–77／23–25／57–60，中行首格 (87–89, 93–96, 100–107)，全帧均 (66, 70, 78–81)，bright 23,092–23,468；原版参考图：135／173／141，(153, 153, 176)，(103, 107, 127)，238,508。那组读数出自另一台机器，跨机只比方向与量级，不逐值对拍。首帧 dump 非确定是待用户裁决项，所以多取几帧报区间。
3. 出包：./war3rs.ps1 package-milestone 跑两次。第一次与旧基线不一致会以 EXIT=1 结束（代码已变，属预期，产物与清单已写），第二次应 EXIT=0；第二跑若 cargo 零重编，match 只是同一文件的空比对，报告里写明。产物在 dist/menu-preview/，核 manifest.txt 的 source-commit。
4. 立即向用户报告：预览包路径与运行命令（dist/menu-preview/menu_preview.exe --datadir testdata/WarcraftIIIFrozenThrone）、读数表、相对第 44/48 轮包的变化方向。然后才进入第二步。

## 第二步（写码）：消费 E-0302 时钟契约

现状：crates/war3/src/render/anima.rs 的 Skeleton::build（约 435–518 行）取「首个 non_looping==0 的序列」的 end−start 作 period_ms，头注（约 57 行）写「序列选一：首程 Stand 区间循环」。先 grep skeleton.evaluate、period_ms、with_menu_skeleton 把调用点列全再动手——已知有：菜单背景在 render/model3d.rs（约 1260–1300 行的 skeleton 段，经 with_menu_skeleton 装入）与 menuflow/ 的帧驱动；对局实体在 render/entity_render.rs 约 433–436 行（game_time_ms.rem_euclid(period)）。e0302.md 的落码契约已静态闭合（索引开发列=消费待写码），适用面写明是 menuflow/model_bg（菜单背景）。

落码范围（只落契约里已闭合的条目）：
① 序列选择：装载时不选，恒 SEQS[0]（菜单语料 SEQS[0]=Stand）；无切换调用；Stand Alternate 的选择入口在 1.27 静态不可达，不建模切换。
② 时间推进：每序列时间存「区间起点＋帧内时间」；每帧 t_seq += (now_ms − last_ms) × rate（rate=1.0，now=帧钟毫秒）；循环序列的帧内时间 mod (end−start)，真模、负数安全；非循环序列（nonLooping）钳尾停活；首帧 dt=0；采样以区间相对时间进行，区间外键不采样。
③ 钟源=全局帧钟（呈现环每帧写）。e0302 未决①（sprite 旗标 0x20000／0x40000 两支）两支推进语义同构，不建模差异，原样登记为未决。
e0302「勘正」一节对 E-0276②、E-0282 N 的两条精化，只在 e0302.md 消费注记里引用，不改他档。

写码前把证据契约和验收输入/预期写进任务记录。落码后 anima.rs 的头注与 Skeleton 文档按契约改写。

文件面：anima.rs 已 1727 行，新增的序列钟逻辑落新子模块（如 render/anima_seqclock.rs），anima.rs 只留调用点与必要改动；render/model3d.rs 与 menuflow/ 只允许改「把钟参数传到求值点」的调用点。Skeleton::build 是菜单与对局共用的：对局实体路径（render/entity_render.rs）不在 E-0302 契约面内，本刀不改它的行为——要改 build 就先确认对局侧既有测试向量不变，否则把「恒 SEQS[0]」的选择逻辑放在菜单侧。不碰：model3d.rs 的混合管线段与 bind group（第 53 轮成果）、render/entity_render.rs 与 render/game_frame.rs 的对局实体求值、render/terrain_*.rs 与 bin/game_client/（世界渲染窗在途）、Title/Logo 装配。

验收（预登记）：合成向量——区间起点非零的循环序列、负 dt 的真模结果、nonLooping 钳尾、首帧 dt=0、跨段键不采样；语料锚——菜单 8 模型 SEQS[0] 的区间值。第二步落码后再取一次同口径读数，与第一步并列（动画相位变了，读数有差异是预期，如实报）。

验证：定向套件＋全量 ./war3rs.ps1 test 与 build；另跑 cargo check -p war3 --features "win32 fontraster" --bins（第 53 轮在这一门发现过 menu_preview 字面量漏字段）。

账目：e0302.md 消费注记；docs/EVIDENCE.md 的 E-0302 行开发列；菜单台账追加一轮（轮号按末轮顺延，第一步与第二步分开记）；docs/TRACKS.md 的「台账末节索引」菜单行、TR-RENDER 可写刀行与 TR-HARNESS 前沿行；README 的菜单像素面一段只按实测读数改。
```

### W：世界渲染线·写码 w44④（前置=M 第一步完成，或走隔离树）

```text
你是 W 窗：纯消费写码，世界渲染线 w44 第④轮——落 cliff 带／水面带的装载链、装配与绘制。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/worldrender-w44d-cliffband-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 先纠正一个前提（本窗第一步就是对账）

docs/TRACKS.md 与世界渲染台账说「下一刀=写码窗（cliff 带容器读取器+装配落码）」，e0300.md 增补六 Q 节与增补七说「文件体读取器=唯一阻塞」「MDL 族全不在档」。这不准确：MDX 文件体读取面早在 E-0235 取证并落码——装载头 FUN_6f819a80、分派表 FUN_6f81b330（22 块）、读原语族、VERS/MODL/TEXS/MTLS/GEOS 记录结构、LAYS 层体 FUN_6f828c60、收尾 FUN_6f81dd60、SNEM FUN_6f83cf00、装载仲裁 FUN_6f81ab30、装配体 FUN_6f749c10（5688B 全尸），实现是 crates/war3/src/model.rs（文件头注与字段注记里逐条列了这些地址，parse() 在约 928 行）。w44③ 查库只查了 REA rawindex，没查到零桥 dump 类的在库证据，所以重取了一轮。

所以本窗不新写第二套 MDX 读取器，MDX 文件体一律走 model::parse。

先读：docs/evidence/e0300.md 全文（重点=增补五 R/S 节：CliffBand 五体链钉、WaterBand 斜坡链；增补六 Q 节：装载链与装配体；增补七 R/S/T 节；消费注记三到五）；docs/evidence/e0235.md（③ MDL 解析核、事实⑧ MTLS/GEOS 二层与装载链上游、事实⑫ 配对机制定谳、事实⑭ FUN_6f749c10 全尸、事实⑰ 装载编排体 FUN_6f748610、事实⑲⑳ 池表 FUN_6f748c90）；crates/war3/src/model.rs 全文件；crates/war3/src/render/terrain_geoset.rs（头注「未闭合面」与约 222 行的 GEOSET_UNSUPPORTED 注册表，现 12 项）、terrain_cliff_types.rs（w44② 落码，装配面复用它）、terrain_geoset_source.rs、terrain_geoset_gpu.rs；crates/war3/src/bin/game_client/main.rs 的对局入口 Geoset 主路径段；世界渲染台账 w41–w44（.zcode/plans/worldrender-parity-ledger.md 后半）。

## 第一步：对账（零码）

把 e0300.md 增补五 R 节、增补六 Q 节、增补七 S 节里涉及文件体读取与装载编排的条目——FUN_6f819a80／6f81b330／6f81ab30／6f81dd60／6f826800／6f828f30／6f82df10／6f828c60／6f83cf00（文件体），FUN_6f748610／6f748c90／6f749130／6f749c10（装载编排与装配）——连同「增补七未决项 1..5」，逐条对 E-0235 与 model.rs，产出一张三列表（E-0300 条目｜E-0235 出处｜model.rs 承载位置），结论分三类：
- 一致：该「未决」项销案；
- model.rs 没有而已有证据：列为补丁候选，带出处；
- 两档冲突：登记勘正候选，归 E-0300 与 E-0235 归属窗裁定，写码按 asm 权威并标注。
不要因为「增补七未决 1..5」的字面就停落，先核它们是不是已经闭了。

## 第二步：落码（只落证据闭合的段，按序，吃不下就停）

① 装载链：CliffTypes 行→模型名→.mdx 路径→按 E-0130 覆盖序从 MPQ 读取→model::parse。变体探测与拼名按 FUN_6f726570／FUN_6f725990（e0300 增补五 S 节）；池查重与缓存按我方缓存承载。模型缺失、解析失败、组表失配都是结构化拒绝面，登记不吞。
② 装配：按 FUN_6f749c10 的模型对象侧契约（e0300 增补六 Q 节＋e0235 事实⑭）——逐 geoset 产节点三流（原始位置／工作位置／法线）、组项（槽号、纹理引用、count、u16 索引）、纹理槽；纹理装载 FUN_6f6fe6d0(0,1)，失败走纯色 FUN_6f04f200。
③ cliff 带：放置 FUN_6f742080→变换 FUN_6f73e130→格角吸附 FUN_6f714650／FUN_6f714520→绘制 FUN_6f736c20／FUN_6f7370a0（e0300 增补五 R 节；6f736c20 在 e0268/e0282/e0290 也有档，先 grep 全文汇总各档判读与勘正再定读法）。
④ 水面带：FUN_6f712950 斜坡链→FUN_6f73f610 变换放置→FUN_6f748380(0xb)→FUN_6f731960／FUN_6f748ed0／FUN_6f747d80→绘制 FUN_6f737500／FUN_6f737620（增补五 S 节）。
⑤ 接进 game_client 对局入口的 Geoset 主路径；GEOSET_UNSUPPORTED 相应销案，断言同步（12 项的计数断言在 terrain_geoset.rs 约 1503 行）。
③④ 之一若本轮吃不下，整段登记为下一刀，不半落。

红线：文本 .mdl 路声明不实现（cliff 实际消费域是二进制 .mdx）。未证层不猜：层表 ctx+0x310 装载写方未定位、TerrainModel+0x78 水纹理指针写方是真空洞（增补五 S/T 节）——水面带若依赖 +0x78 而写方未证，把那一面登记为阻塞，其余照落。w41 三图帧哈希与既有钉值（BootyBay flat 10313、oracle hash 14a5b31f…、w44② 的 rebuild=refs2/nonE4265）除非被本刀证据直接推翻，否则保持。

文件面：新增 render/terrain_cliff_band.rs、terrain_water_band.rs、terrain_model_load.rs（名称可按职责调整）；terrain_geoset.rs（已 1735 行）只改注册表与调用点；render/mod.rs 只加 mod 声明，按该文件既有行尾写（它曾被整文件翻过行尾）；bin/game_client/main.rs 只改对局入口装配段。model.rs 只允许对账出来的直接补丁，且每处有证据出处。不碰：render/anima.rs、render/model3d.rs 的混合管线段、menuflow/（菜单窗在途）、world_runtime/。测试落新文件。

验收：预期值由探针机械生成（沿 evidence/parsers/e0300-band2-consume-probe.py 与 e0300-w45-rebuild-probe.py 的做法，探针入 evidence/parsers/，双跑同哈希）；语料=三图（Booty Bay／Lost Temple／DotA v6.83d）真档的 CliffTypes 与 cliff/水面 .mdx；GPU 套件与合帧 oracle 保持；Booty Bay headless smoke 的 SCENE-GEOSET 审计行对上探针钉值。

验证：定向套件＋全量 ./war3rs.ps1 test 与 build（多窗并行的口径见公共纪律记忆的「多窗同时构建」与「验证与收尾」两节）。

账目：e0300.md 新增消费注记（含对账表、补丁清单、勘正候选——其中写明增补六 Q／增补七「文件体读取器=唯一阻塞」「MDL 族全不在档」两处表述与 E-0235 重叠）；docs/EVIDENCE.md 的 E-0300 行开发列；世界渲染台账新一轮；docs/TRACKS.md 的 TR-RENDER 可写刀／待取证行与「台账末节索引」，把「cliff 带容器读取器」改述为「复用 model::parse」。
```

### B1：对局主线·取证（运动执行的剩余静态面；可立即开，桥热后投 job）

```text
你是 B1 窗：纯取证，对局主线——把「单位按命令持续移动」还差的几块静态证据补齐。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/battle-motion-static-evidence-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

先读：docs/evidence/e0250.md 全文（主班、增补一至三、三节消费注记——尤其事实Q「0xd019c 到期链全闭」与消费注记里「tick 接线=0xd019c 实参供给层=取证缺口」）；docs/evidence/e0284.md（运动链 G 清单，增补二=十二项终态）；.zcode/plans/ev-movexec-consume-e0250-20261117.md、ev-motionchain-e0250-20261118.md；.zcode/plans/runtime-probe-batch-request-20261125.md 的批次 B；现行 crates/war3/src/world_runtime/motion_exec.rs 与 motion_chain.rs 的模块头「未闭边界」；对局台账里运动相关的收班节。

现状：执行核、泵、延迟体、装载 setup 都已转录并接线（motion_chain_e0250、motion_g_e0284 绿），但两样东西还靠显式供给或没落到体级：
(1) 六个 BSS 运行期 cell：DAT_6fbb81d4（零元）、DAT_6fbc6a48（步进门 2 乘子）、DAT_6fbc6a4c（尾乘窗）、DAT_6fbb81d8（夹取减数）、DAT_6fbb82d4（泵步长）、DAT_6fbb8238（地图域钳制界）。磁盘镜像为零，现行由 MotionCells 显式供给，缺省 0 只是构造便利。
(2) 到期派发目标：FUN_6f037190 对 [obj vt+0x48] 的调用体没取（obj=队节点 +0x18 的运动组件），现行 dispatch_outcome 只建模派发门。

目标（按价值序）：
① 六个 cell 的写站：对每个地址做全 .text 的 disp32 扫描（可参照 evidence/parsers 里现成的零桥扫描脚本；本机用 capstone 版），命中逐体定性出写站（初始化器／配置装载），体级反编译给出真值或取值来源。写站定不到就如实登记「只能运行期读」，并写清探针要读的地址与采样时机。
② 派发目标体：钉运动组件自身的 vtable 与 vt+0x48 的体级，连同 0xd019c 实参供给层（e0250 消费注记登记的缺口：6b2480 主臂穿行为域／订单记录链等未档体）。在档线索有两条，先核它们是不是同一个对象：延迟对象的 vtable 表窗 0x6f9ebe70..0x6f9ebf18（槽 0x6f9ebf08=FUN_6f6b2480，类名未钉，E-0250 事实Q／E-0284 G8）与队节点类 NIpse::CSiRequest<CPrBehavior,J>（池 TD 串直读，entry+0x18=comp）。
③ 模块头「未闭边界」其余各项：角度主臂（FUN_6f1b6f70 门后 FUN_6f052db0）、FLT_MAX 三连（FUN_6f10c690／6f11f460／6f11f480）、ce30 增量写第二原语、预步 callee（FUN_6f11e060／6f1203a0）、重插臂 FUN_6f036530、堆弹核 FUN_6f0321e0 与 sift-up FUN_6f032700、三 walker（0325c0／032600／0325e0）与 FUN_6f036fb0 的体级同一性、prov+0x70/+0x74 锚与帧的更新写方。先查库，在库的不重取。

产出：e0250.md 增补节＋一节「落码契约」（cell 真值或来源、派发目标体、各未闭边界的处置）；docs/EVIDENCE.md 的 E-0250 行开发列（顺带把「G1..G12 沿留」改成与 E-0284 增补二一致的现状）；对局台账追加一节；docs/TRACKS.md 的 TR-BATTLE 待取证②行。

红线：不用「方向×速度×夹取」之类的经验公式补洞；估的值、缺省 0 都不能登记为真值；运行期值与静态值分开写。

撞面：对局线的攻击域文件（crates/war3/src/world_runtime/attack_*.rs）与 e0257.md 不碰。对局台账与 TRACKS 的 TR-BATTLE 行是共享面，提交时只带本窗增量。

验证：零行为代码不跑全量；改了索引行就跑 evidence_index_format 套件并须绿，任务记录如实写聚焦口径。
```

### S：melee 停点图盘点（只加测试与盘点文档；前置=M 第一步完成，或走隔离树）

```text
你是 S 窗：只加测试与盘点文档，不改行为代码。目标=给「普通 melee 完整一局」量出一份停点图，回答「现在离能完整打一局还差哪些块、谁最先挡住」。任务记录=.zcode/plans/melee-stopmap-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

背景：对局 e2e 现状是 200 帧 headless digest（crates/war3/tests/melee_parity_e2e_b8.rs：25ms 步，B8_FRAMES 可覆写帧预算；开跑站 net_join→state3→playing 是显式注入，E-0231 触发源未证纪律）。脚本可见面（native_coverage_audit_e0211）：common.j 声明 1160 名，有臂 234、未转录 926。AI、英雄、物品、技能、昼夜未开工（docs/matrix.md 3.3 节）。

做法：
1. 先查既有测试怎么走到各步：melee_parity_e2e_b8.rs（装配方式）、unit_cmdexec_e0250.rs 与 motion_chain_e0250.rs（下单与移动的正式入口），以及按名相关的 economy_harvest_e0256_e0258.rs、order_validation_e0261.rs、entry_cmdqueue_e0231.rs、netcmd_*.rs（都在 crates/war3/tests/，先读确认各自覆盖到哪一步）。复用它们的装配写法，但不改这些文件。
2. 新增一个测试文件，沿 melee_parity_e2e_b8 的正式入口（真图 Booty Bay／Lost Temple），把驱动帧窗从 200 帧延长到数分钟游戏时间，按脚本投递一条人类开局序列：选农民→采金→建建筑→训练→进攻移动。
3. 每个 Pending／Unsupported／结构化拒都从 journal 收集成行。投递需要而证据未闭合的输入面，如实记为「入口不可达」并写明卡在哪，不合成越过。
4. 门控：数分钟的长跑用例用环境变量门控（沿 B8_FRAMES 先例），默认门内只留秒级回归用例，不把长跑塞进 ./war3rs.ps1 test。

产出：
- .zcode/plans/melee-stopmap-<日期>.md：按「谁最先挡住正常一局」排序的停点表——停点、所在子系统、对应 E-ID 与未决号、缺的是静态证据还是运行期值、下一向量。
- 明确写出两件事：AI 脚本（StartMeleeAI／common.ai）在正常一局里的位置与当前停点；运动执行的六个运行期 cell 与派发目标缺口在真实一局里会不会先挡住（B1 窗在补这两块的静态证据，本窗只报现象）。
- docs/matrix.md 第 3 节对应行的未决列回写（纯追加口径，不删行）。

文件面：只新增 crates/war3/tests/ 下的测试文件与任务记录，改 docs/matrix.md。不碰 crates/war3/src、证据详情档、台账。

验证：新增测试（门控内外各跑一次）＋全量 ./war3rs.ps1 test（多窗并行的口径见公共纪律记忆的「多窗同时构建」与「验证与收尾」两节）。测试绿不等于一局能打完，报告只陈述停点事实。
```

## 第二轮（各自前置收口后派；B2 已落地＝R35，B3／A 未派）

### B2：对局主线·写码（运动执行真值接线；前置=B1）

```text
你是 B2 窗：纯消费写码，对局主线——消费 E-0250 新增补节的落码契约，把运动执行里还靠显式供给或没接到体级的部分接到真值。零 REA job、零 War3.exe 启动。前置=B1 取证窗已收口。任务记录=.zcode/plans/battle-motion-consume-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

范围只认 B1 交付的契约：
① MotionCells 六个 cell 改由 B1 定到的写站真值或来源供给；定不到的保持显式，不填经验值。
② 到期派发目标按取到的 vt+0x48 体转录，替换或补全现行 dispatch_outcome 的门模型；0xd019c 实参供给层同批处置。
③ motion_exec.rs 模块头「未闭边界」里 B1 闭掉的项逐项转录，没闭的原样保留。
文件面=crates/war3/src/world_runtime/ 下 motion_exec.rs、motion_chain.rs 及其测试（motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、melee_parity_e2e_b8）。motion_exec.rs（1348 行）与 motion_chain.rs（1249 行）已超 1000 行，新增落子模块。tick_exec.rs、world_entry.rs 的入口段本轮不改；确需接线变更时登记给整合窗。

验收：V-M1..V-M8 既有向量全保持；新增向量覆盖对 cell 真值敏感的分支（零元、步进门、尾乘窗、钳制界）与派发目标各支；melee e2e 用真图跑一条「下令→逐帧位移→到达」的位置链，不直调 apply_step、不手工注入状态。验证=定向＋全量 ./war3rs.ps1 test 与 build。账目=e0250.md 消费注记、docs/EVIDENCE.md 的 E-0250 行、对局台账、docs/TRACKS.md 的 TR-BATTLE 行。
```

### B3：对局攻击域·取证（E-0257 增补六沿留；优先级在 B1 之后）

```text
你是 B3 窗：纯取证，对局攻击域——收 E-0257 增补六沿留①余半..⑥。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/battle-atk-rest-evidence-<开工日期>.md（台账轮号按收班时的末节顺延）。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

先读：docs/evidence/e0257.md 增补六全节（事实A–E、余量面十六件、沿留、落码契约）与消费注记八（R33）；evidence/summaries/e0257r32-atk-ev.txt；对局台账 R32–R33。

沿留现状（R33 后）：①余半=FUN_6f17a710 哈希核与 DAT_6fbe6130／6158 两表基身份（6f327020 两出口裸 RET 已由 R33 asm 直读升格，不重取）；②写站 152 站逐体域语义（FUN_6f66c930／FUN_6f656da0 两站库内互证，其余噪声甄别）；③0xa9／0xaa 码级语义；④FUN_6f6bd110 asm 与 CWidget vt+0x13c 谓词（vt+0x12c）语义；⑤四宿主上层函数级 resolve；⑥FUN_6f02a380 键名。

方法：查库先行（docs/evidence/ 全文＋evidence/summaries/，不能只查 rawindex）；空洞才投 job，小批打包；先 asm 后伪码；raw、job、parser、summary 入 evidence/，摘要双跑同哈希。每条结论标适用范围，交付「可落码分支＋仍阻塞分支」。

产出：e0257.md 增补节；docs/EVIDENCE.md 的 E-0257 行增补列 token；对局台账新一轮；docs/TRACKS.md 的 TR-BATTLE 待取证①行。

撞面：运动执行面（e0250.md、e0284.md、motion_*.rs）归 B1／B2，本窗不碰；0xd019c 供给层归 B1。

验证：零行为代码不跑全量；改了索引行就跑 evidence_index_format 套件并须绿，任务记录如实写聚焦口径。
```

### A：AI 脚本域·取证首班（前置=S 的停点图确认它在正常一局里的位置）

```text
你是 A 窗：纯取证，AI 脚本域首班。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/ev-ai-script-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

先读：docs/matrix.md 3.3 节 AI 行；.zcode/plans/melee-stopmap-<日期>.md（S 窗产出）里 AI 的停点；docs/evidence/e0211.md（JASS 脚本域）与 native 注册表；.zcode/plans/ev-script-bootstrap-20261117.md（脚本引导：生效覆盖序与两站装载时点）。

目标：把「打电脑」这条链的静态面铺开——StartMeleeAI 及 melee 初始化里的 AI 启动调用链；各族 AI 脚本的装载（文件清单以 E-0130 覆盖序下 MPQ 的实际列举为准，不凭印象；含生效覆盖序、装载时点、与地图自带 AI 脚本的关系）；AI 脚本入口与回调（每帧／每事件）；AI 专用 native 族的注册与分派入口；AI 与玩家命令、单位控制、建筑放置的交界（只钉交界站，不深入各域）。

产出：独立新面则核号登记新 E-ID（登记前先确认该号未被认领在途）；docs/matrix.md 3.3 节 AI 行状态与未决列；docs/TRACKS.md 给 AI 立轨或挂 TR-BATTLE（轨道归属写明理由）；交付「可落码分支＋仍阻塞分支」与下一批取证清单。

验证：零行为代码不跑全量；改了索引行就跑 evidence_index_format 套件并须绿，任务记录如实写聚焦口径。
```

## 候选池（不同时铺开，按需取用）

- **菜单原版同相位对拍**（第 53 轮沿留）：需要原版侧同相位、同宽高比取帧，归他机或用户手动配合，不是提示词能独立派发的窗口。它闭合之前，菜单像素面不标通过。
- **生产真完成站**（E-0256 未决③）与 Queue 槽 0x2100001 语义：取证。四体＋桩＋三槽体全链已查且无新向量，开工先查库（docs/evidence/ 全文）评估有无新入口，没有就登记。
- **E-0258 采集 UD 侍僧链与未决①–⑦**、**E-0259 迷雾 R-F1/F3/F4 与 GPU 消费**、**E-0261 寻路 N1..N9**、**E-0265 单位态族与场景管线（U-B 余半、U-C）**：各设纯取证窗，登记后再派消费窗。对局线的建议顺序=运动执行→生产完成站→采集→迷雾消费→单位态族→攻击域沿留。
- **世界渲染余项**（等 W 窗对账后再定哪些真未闭）：层表 ctx+0x310 装载写方、TerrainModel+0x78 写方、FUN_6f73f7a0 细读；W 对账表里列为「model.rs 没有而已有证据」的补丁若 W 没吃完，单独小刀。
- **E-0303 第 52 轮未决**：可见度记录带构建体与种群（⑬；运行期单点=菜单态读 `[ctx[1]+0x8c]`，推断级预期 5——若证实记录带覆盖无轨件，契约 7 需反转）、FUN_6f13c1b0／c270 两 UV 域体（非阻塞）、加色 5 件 q1 带缺席机制。与 M 窗串行。
- **其余轨道的可写刀**（都小，适合填空）：E-0287 三屏 slot55 对表消费；E-0273 余 C 类屏；E-0289 余面（偏好→控件初值写序）；E-0221 余项（Storm!590 哈希核）。E-0288 趟容器头公式与 E-0291 装配在 render/ 的趟提交路径上，与 M 窗（model3d.rs）相邻，M 收口后再派。
- **其余轨道的待取证**：E-0270 timer 值源（装载器时长写方）；屏 7 两贴图链读缺失成因；Title 装配面（boot 已直达主菜单，优先级下降）；E-0235 A2 残面（挂入站 FUN_6f0cb500、RIBB 0x6f73a830）；E-0279 未决①③④；E-0217 八未决与 E-0294 未决③。

## 第三批（现行；快照 HEAD=`ad0a5eae`，2026-11-26 深夜核）

第二批的落地情况：M＝菜单台账 R54／R55（4f776526＋5895ed3f）、W＝世界渲染 w44④（a518cb72）、B1＝对局 R34（c6ec93ff）、B2＝对局 R35（ad0a5eae）。三条线各自收班时都把下一刀写进了 `docs/TRACKS.md` 前沿行，本批按那三行定。

**开窗前须知（本节不贴给窗口）**

- **四窗可以同时开。** J 是唯一的构建窗；三个取证窗不改 `crates/`、不构建，J 的主目录全量门只含它自己的改动。
- **为什么这批只有一个写码窗**：三条线都刚消费完，下一步各卡在一个证据面上——世界渲染缺变换步的矩阵原语（cliff／水面带画不出来）、菜单缺「层 alpha 到底生不生效」的种群规则（全帧仍约 1.4× 偏暗没法定因）、对局缺地图域下界。不需要等新证据就能写的只有「把运动链接进真实对局」。
- **J 与 T1 是同一条线的并行**：J 把地图域下界留成显式占位（缺省 0，负坐标目标会被钳到 0），T1 闭掉之后 J 的成果再补一小刀接真值。两窗都会给 `e0250.md` 与对局台账追加节，任务段里已写明各自只追加文末、提交前重取 HEAD。
- **REA 桥仍是冷的**，不阻塞：三个取证窗都走零桥 capstone 通道（今晚 B1、W、第 52 轮三个窗全程零桥收班）。想多一路 Ghidra 伪码可以在普通终端预热。`--status` 报的「队列中任务」是各窗的探针文件，不是真 job。
- **fetch**：2026-11-26 深夜本机 `git fetch` 连续两次 TLS 握手失败；本地 HEAD 与最后一次成功拉到的 origin/main 同为 `ad0a5eae`。另一台机器若在那之后有推送，这边还看不到——开窗前先确认能 fetch。
- **验证基线**：HEAD `ad0a5eae` 主目录直跑＝296 个结果块、3026 passed／0 failed／0 ignored，build exit 0（R35 任务记录）。
- **菜单线还欠你一句话**：`dist/menu-preview/` 现在是第 55 轮包（source `4f776526`）。第 54 轮读数显示上方中部暗区已消除量级差，但全帧仍约 1.4× 偏暗、bright 反向背离。你的目测结论还没回到台账；原版同相位对拍要他机或你手动配合，不是提示词能派出去的窗口。
- **仍未派**：S（melee 停点图盘点——放到 J 收口之后做更有意义，那时运动链已接通）；B3（攻击域沿留取证）；A（AI 脚本域首班，前置 S）；生产真完成站取证（E-0256 未决③）。

### J：对局线·整合窗（写码；运动链装配期挂接）

```text
你是 J 窗：纯消费写码，对局线——把运动链接进真实对局。R35（ad0a5eae）把运动域真值落了码，但挂接接口在 crates/war3/src 里零产品调用方：world_entry.rs 的 set_motion_cells（约 1263 行）、set_motion_domain_face（约 1268 行）、unit_commands_mut（约 1256 行）没人调，motion_chain.rs 的 UnitCommandRuntime::attach_unit（约 337 行）只在模块内测试里被调。结果是真实对局里运动链是空的，R35 的 e2e 靠测试代码手工挂入单位才走通。本刀做装配期挂接：单位进入世界的同时进入运动链，对局入口不靠任何手工挂接。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-motion-wire-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

先读：docs/evidence/e0250.md 增补四与消费注记四（重点=「登记给整合窗」「沿留」两节）；.zcode/plans/battle-motion-consume-20261126.md（R35 的 §3 证据契约表、§5 未决①⑥、§6 验收）；.zcode/plans/battle-motion-static-evidence-20261126.md（R34）；对局台账 R34–R35；crates/war3/src/world_entry.rs（约 1253–1289 行的运动与位置接口段，begin_world 约 651 行、start_world_from_chain 约 728 行、net_event_playing 约 815 行）；crates/war3/src/world_runtime/motion_chain.rs（attach_unit、set_unit_speed、模块头「产品承载注记」）；crates/war3/tests/melee_parity_e2e_b8.rs 的 b8_open 与 b8_motion_position_chain_real_map（R35 的 e2e 是怎么取到单位、位置、速度的）。

写码前逐项查库，把四个挂接输入的证据出处列进任务记录——有证据的接，没证据的保持显式并登记：
① 单位位置：doo 放置记录与脚本创建单位的坐标。R35 的 e2e 已经取到，查它用的是哪个已登记读取面（E-0241、E-0253 及后续），复用，不另写。
② 单位速度：对象库 umvs，同上。
③ 订单掩码与死亡旗：attach_unit 的 masks 与 death_flags_5c 两个实参现在只有测试夹具值（UnitOrderMasks::open(1, 1) 一类）。查 E-0250 事实K（订单 id 全集）与 E-0210 命令域能不能给出真值；取不到就用产品现有的保守掩码，并在任务记录与代码注记里写明是工程承载。
④ 地图域下界 [Agile+0x6c/0x70]：未证，对局取证窗（T1）正在补。本刀不填经验值：MotionChainCells 的 map_lo_x／map_lo_y 保持显式缺省，并在对局入口的审计行里明示「地图域下界=占位」，让看日志的人知道负坐标目标会被钳到 0（Booty Bay 玩家 0 的单位在负 x 区）。

落码范围：
A. 装配期挂接。读源码定站：原则是单位进入世界单位集合的同一个站（世界成型、doo 放置、脚本创建单位之后）就把它挂进运动链，不新增阶段。对每个单位调 attach_unit（位置、速度、掩码、死亡旗）；set_motion_cells 传静态初值（MotionChainCells::default，R35 已把七 cell 静态初值接成缺省）；set_motion_domain_face 按现有可走性格面供给，没有就传 None 并登记。
B. 后续创建的单位。脚本在对局中创建的单位也要进运动链：找到脚本单位创建后进入世界集合的站，同样挂接。单位死亡或移除时的脱钩按 E-0264 停单面的既有承载走，不扩面。
C. 位置单一源。world_entry.rs 的 unit_position（约 1287 行）注记写明它是 JASS 查询、实体快照、呈现接口共用的读面。逐个核对这些消费方现在是不是真的从它读：是就记一笔；还在从别处读坐标的只列进任务记录，本刀不改它们。
D. 入口不加手工挂接。玩家与脚本的移动订单经既有正式入口（submit_unit_order、出站、frame 内泵）进运动链，产品入口不得由测试或入口代码调用 attach_unit。
E. 测试。新增一个 e2e 文件：真图 Booty Bay，沿 b8_open 的装配方式开到开跑站，不调 attach_unit、不调任何 set_*，投递移动订单后断言单位逐帧位移与到达；地图域下界的占位行为照实断言并注明是占位。melee_parity_e2e_b8.rs 里的 b8_motion_position_chain_real_map 保留作对照，该文件只允许最小改动。

文件面：crates/war3/src/world_entry.rs（1824 行，只改装配段与运动接口段）、world_runtime/motion_chain.rs（1325 行，只在挂接 API 确需改签名时动；新增逻辑落子模块）、必要时 worldstart.rs 与 world_runtime.rs 里的接线行、新 e2e 测试文件。world_entry.rs 是多窗高频共享文件：开工与每次提交前都 git diff 看有没有他窗在途 hunk，有就只提交自己的增量。不碰：world_runtime/attack_*.rs 与 e0257.md（攻击域）、render/、menuflow/、tick_exec 域里与运动无关的段。

验收（预登记）：零手工挂接 e2e 绿；V-M1..V-M8 与 R35 的 27 个新增向量全保持；审计行给出「世界里可移动单位数」与「运动链里单位数」两个数并相等；地图域下界占位行可见。

验证：定向套件（新 e2e、melee_parity_e2e_b8、motion_truth_e0250、motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、evidence_index_format）＋全量 ./war3rs.ps1 test 与 build。并行的三个窗都不改 crates/，主目录全量门只含本窗改动，跑前后 git status 核对后可直接作正式数。

账目：e0250.md 文末追加消费注记五（四个挂接输入逐项的证据出处、位置消费方核对表、未接项）；docs/EVIDENCE.md 的 E-0250 行开发列；对局台账新一轮（轮号按收班时末节顺延）；docs/TRACKS.md 的 TR-BATTLE 前沿行与「台账末节索引」。对局取证窗（T1）同时在给 e0250.md 与对局台账追加节：提交前重取 HEAD，只在文末追加，冲突就 fetch 后重放。
```

### T1：对局线·取证（运动域收尾＋给整合窗补证据）

```text
你是 T1 窗：纯取证，对局线运动域收尾，并给整合窗补证据。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/battle-motion-ev2-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

背景：R34（c6ec93ff）用零桥 capstone 把运动域的静态面铺完（evidence/summaries/e0250e-bodies-asm.txt，6674 行），R35（ad0a5eae）落码时留下一批未闭项，并登记了「真实对局里运动链为空」的接线面。整合窗（J）正在并行做挂接，它缺的硬证据是地图域下界；你把这块和 R35 沿留一次收掉。

先读：docs/evidence/e0250.md 增补四（事实U..Y、勘正候选、落码契约、沿留）与消费注记四（勘正候选 10..14、沿留、「登记给整合窗」）；docs/evidence/e0284.md；evidence/summaries/e0250e-cells-dispatch.txt；evidence/parsers/probe_e0250e_cells.py 与 probe_e0250e_bodies.py（R34 的零桥扫描器与体反汇编器，直接复用它们的边界判定与自检）；.zcode/plans/battle-motion-static-evidence-20261126.md 的「实录」一节（R34 踩过的锚点与边界坑）；.zcode/plans/battle-motion-consume-20261126.md 的 §4 与 §5。

目标（按价值序）：
① 地图域下界 [Agile+0x6c/0x70]：Agile 是哪个对象（从读点反查 this 链与 RTTI），+0x6c 与 +0x70 两个浮点的写方与取值来源（初始化缺省、地图装载或边界设置时的写入）。在库线索：e0250.md 消费注记四「沿留」里 provider 域单位一节（FUN_6f773bf0 给 fba0 的五参先减 [Agile+0x6c/0x70] 再经 clamp_bits）；Agile 这个名字在 15 个证据档里出现，先 grep「Agile」加这两个偏移把已有的读点与写方线索收齐。交付：下界的真值来源（静态值，或「由哪个调用站写入」），以及它与世界坐标、provider 域（clamp_bits 的 ÷2⁵）之间的换算关系。
② 装配期挂接的引擎侧读点（给 J 窗对拍用）：单位运动组件 CBhPoProjectile 在单位创建时怎样被初始化——位置与速度从单位的哪些字段或 vt 槽读、订单掩码初值来自哪。从 R35 的 e2e 用到的两个量反查：位置=放置事实、速度=对象库 umvs。已知锚：CUnit 初始化器 FUN_6f66c930（E-0257 增补六事实E 有档）、句柄解析体 FUN_6f037350（多档有引用）、comp 解析门 FUN_6f773b90（comp=*(*(X+0xa8))）。交付：一张「挂接输入→引擎读点」对照表，写明 J 窗的四个输入里哪些与引擎读点同源、哪些只是工程承载。
③ R35 沿留，按序：FUN_6f10c3c0（ce30 超限缩放支，内调 FUN_6f054380，体不在库）；'e~jp' 后续请求条目到期时的消费站（vt+0x48 第二支把 [entry+0x1c] 当对象指针，而该条目的 +0x1c 是 fourCC）；FUN_6f11da90 的调用站与 this 身份（勘正候选 14）；类型 #1 的时同步 FUN_6f034fd0 与堆弹核 FUN_6f0320d0 逐句；prov+0x88 构造初值；provider 域单位（与①合看）；CMissileBounce 在单位移动订单中的角色、X 的类与 X+0xa8 写方、FUN_6f661060 跳表各臂、FUN_6f6afb60 主路各 callee。

方法：查库先行（docs/evidence/ 全文、evidence/summaries/、evidence/parsers/_dump/，不能只查 REA rawindex）。本机桥冷不阻塞：沿 R34 的零桥 capstone 通道取 asm；桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项，非阻塞）。函数边界以 R34 脚本的边界规则裁定（它的实录记了 CC 填充后首字节的假锚点坑）。判读先 asm 后伪码；位型值由脚本内的软浮点位级模型算出，不手算；负结论须两个独立通道。脚本与产物入 evidence/parsers 与 evidence/summaries，摘要双跑同哈希。

产出：e0250.md 文末追加增补五（事实从 Z 起编；①②各一节；沿留逐项处置）加一节「落码契约」（地图域下界来源与换算、挂接输入对照表、R35 沿留各项的可落码面）；docs/EVIDENCE.md 的 E-0250 行增补列 token；对局台账新一轮（轮号按收班时末节顺延）；docs/TRACKS.md 的 TR-BATTLE 待取证与前沿行。每条结论标适用范围，运行期值与静态值分开写。

撞面：整合窗（J）在改 crates/war3/src/world_entry.rs 等文件，并给 e0250.md、对局台账追加节——本窗零 crates/ 触碰；e0250.md 与对局台账提交前重取 HEAD、只在文末追加，冲突就 fetch 后重放。e0257.md 与攻击域不碰。

验证：零行为代码不跑全量；改了索引行就跑 evidence_index_format 套件并须绿，任务记录如实写聚焦口径。
```

### T2：世界渲染线·取证（cliff／水面带绘制的前置）

```text
你是 T2 窗：纯取证，世界渲染线 w44 第⑤轮——收 cliff 带／水面带绘制的前置。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/worldrender-w44e-matrix-ev-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

背景：w44④（a518cb72）落了模型装载链与装配体，cliff 带／水面带的放置、变换、吸附、绘制整段没落，原因写在 docs/evidence/e0300.md 消费注记六的「阻塞清单」：变换体 FUN_6f73e130 依赖的矩阵原语本体不在库。你把这批向量取全，交付带绘制的定稿落码契约。

先读：docs/evidence/e0300.md 消费注记六全节（对账表、阻塞清单）与增补二 H、增补三 J·K、增补四 L、增补五 R·S、增补六 O·Q；.zcode/plans/worldrender-w44d-cliffband-20261126.md（w44④ 任务记录，含「后续消费接口」）；evidence/parsers/e0300-w44d-static-pins-probe.py（w44④ 的零桥静态钉值探针，复用它的读字节与断言写法）；evidence/parsers/zero_disasm_func.py 与 probe_e0250e_bodies.py（函数体反汇编先例）；世界渲染台账 w41–w44 第④轮。

目标（按价值序）：
① 五个矩阵原语本体，全库只有名字没有体：FUN_6f1ad590（绕轴旋转换阵；FUN_6f73e130 两调，实参 角=DAT_6fb6a66c×−90.0、轴=(0,0,1)、1）、FUN_6f1ab630（逐顶点变换：节点 +0x44 位置，param_4≠0 时 +0x54 法线）、FUN_6f1ade60（平移写入）、FUN_6f729040（FUN_6f73e130 第 2 调，恒等阵之后，角色未明）、FUN_6f726380（FUN_6f73f610 首调，出参=斜坡最小层）。每个要全尸加 asm，答清：矩阵布局（行主还是列主）、乘法方向、角与轴的用法、第三参含义、逐顶点变换是否含平移、法线怎样变换。
② 连带同批，在库只有伪码、寄存器实参被隐藏的 12 体的 asm：FUN_6f73e130、6f742080、6f73f610、6f714650、6f714520、6f712950、6f712360、6f726570、6f725990、6f725bc0、6f748380、6f733040。其中 6f714650、6f714520 在 e0252、e0268、e0282、e0298 多档有引用，先汇总各档判读与勘正再取。
③ 三个零散值：FUN_6f703b80 调用站的 EDX（缺省纯色桶类别，等于 FUN_6f73c520 或 FUN_6f6fe6d0 返回时的 EDX）；DAT_6fbede6c 的写方（E-0249 R3 裁决为 −256.0，写方未证）；TerrainModel+0x78 水纹理指针的写方（增补五 S、增补六 P②的真空洞，水面带绘制读它）。
④ 定稿：把阻塞清单里的「在档待消费面」（FUN_6f736c20 逐纹理槽绑定后画该节点全部组；FUN_6f737500 水面带块级 quad）与①②③合成一节「cliff 带／水面带放置·变换·吸附·绘制落码契约」，写清每一步的输入、输出、常数位型与适用范围；仍缺的单列。

方法：查库先行（docs/evidence/ 全文，不能只查 REA rawindex）。本机桥冷不阻塞：沿零桥 capstone 通道取 asm；桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项）。函数边界沿 probe_e0250e_bodies.py 的边界规则；判读先 asm 后伪码；浮点常数给位型；负结论须两个独立通道。脚本与产物入 evidence/parsers 与 evidence/summaries，摘要双跑同哈希。

产出：e0300.md 文末追加增补八（事实、勘正候选、定稿契约、未决）；docs/EVIDENCE.md 的 E-0300 行增补列 token；世界渲染台账新一轮；docs/TRACKS.md 的 TR-RENDER 待取证与前沿行。

撞面：零 crates/ 触碰。菜单取证窗（T3）在给 e0303.md、e0302.md 与菜单台账追加节，本窗不碰那两档。

验证：零行为代码不跑全量；改了索引行就跑 evidence_index_format 套件并须绿，任务记录如实写聚焦口径。
```

### T3：菜单线·取证（层 alpha 是否生效＋采样核键范围构造）

```text
你是 T3 窗：纯取证，菜单像素面——解释第 54 轮读数留下的未决，并闭掉 E-0302 的采样核键范围构造。零 crates/ 触碰、零 War3.exe 启动。任务记录=.zcode/plans/menu-evidence56-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

背景：第 53 轮落了 E-0303 契约 4/7/8。第 54 轮同口径读数（.zcode/plans/menu-readout54-e0302-20261126.md）：上方中部暗区已消除量级差（上带中格 27→95.6），但全帧均仍约 1.4× 偏暗，bright 反向背离（23,264→17,761，参考 238,508），减量集中在中带列1（x200–400，y200–400）与底带四格。第 55 轮落了 E-0302 时钟契约时间面，发现角层 Death 播完后左下格变亮（luma 86→110），原版应有与否未定。本窗零码，只取静态证据。

先读：docs/evidence/e0303.md 全文（重点=事实⑬ 及其「残差」、事实⑮、落码契约 4/7/8、可直接落码清单、未决项、第 53 轮消费注记）；docs/evidence/e0302.md 全文（事实④、落码契约、未决④、第 55 轮消费注记的「不落」一节，取证入口写在那一节）；docs/evidence/e0276.md（事实①②：插值基表与采样核结构）；docs/evidence/e0282.md 的 N 节；docs/evidence/e0234.md（六档混合表与 alpha ref）；.zcode/plans/menu-readout54-e0302-20261126.md（读数表、宏格差、「语料普查」一节的三读法约束）；菜单台账第 51–55 节；evidence/parsers/zero_disasm_func.py 与 e0303_matfmt_extract.py（第 52 轮的零桥通道与断言式提取器）。

目标（按价值序）：
Q1 可见度记录带的构建体与种群（E-0303 未决①；直接决定契约 7 是否反转）。已知：层 alpha 在 FUN_6f13c890 第二循环写进帧字节作初值；消费端 FUN_6f77c440 读记录带 @ctx[1]+0x88（0x20 步，+0x1c=帧字节偏移），采样器 kind==0 分支（无轨→缺省 1.0→写 255）在场；若记录带含有 KGAO 无轨 geoset 的记录，初值会被逐帧覆写成 255，层 alpha 不生效。第 52 轮是推断级读法（记录带只含有轨件，加色 5 件的初值存活），依据是运行期 fb 全 255 与菜单语料 GEOA 仅 5 条 KGAO。要做的：静态定位记录带的构建体与写入站（谁、按什么条件把哪些 geoset 的记录放进带；计数 @ctx[1]+0x8c），给出种群规则；判不清就把需要的运行期读点（地址、时机、预期值）写清，交用户决定是否安排运行期单点。
Q2 采样核的键范围构造（E-0302 未决④；决定角层 Death 尾帧姿态是不是原版行为）。取证入口在第 55 轮消费注记：装载期帧范围构造站（0x8c 区间记录→[ctx+0xc]+seq*8={首帧,帧数}）与定位体 FUN_6f789eb0 对区间端（[[ctx+0x18]]+seq*0x8c+4）的使用；采样分派体 FUN_6f77a720（E-0276 有档）。要答清三件事：时刻落在序列区间内而轨上无键时取什么；时刻等于 end 的端点键算区间内还是区间外；时刻早于首键或晚于末键时取什么。答案要能对上第 55 轮登记的三条语料约束（tests/anima_seqclock_e0302.rs 的 corpus_unresolved4_* 三测）。
Q3 前两问收口后若有余量：加色 5 件 q1 带缺席的机制（E-0303 未决③、事实⑮）；趟记录 +0x20 与 +0x24 两个 UV 域体 FUN_6f13c1b0、FUN_6f13c270（未决②）。这两项与全帧偏暗有没有关，只按证据说，不预设。

红线：不把读数当规则——bright 背离与全帧偏暗的归因必须有写方体级证据或直读实值；不做任何视觉判读，不改参数，不重打预览包。原版同相位对拍归他机或用户手动，不在本窗。

方法：查库先行（docs/evidence/ 全文与 evidence/summaries/，不能只查 REA rawindex——FUN_6f77c440 在 e0235、e0282、e0303 三档已有引用，先收齐）。本机桥冷不阻塞：沿零桥 capstone 通道取 asm；桥若被用户预热，再补 Ghidra 伪码与 xrefs。函数边界沿 probe_e0250e_bodies.py 的边界规则；负结论须两个独立通道。脚本与产物入 evidence/parsers 与 evidence/summaries，摘要双跑同哈希。

产出：e0303.md 文末追加增补节（事实从⑯起编：Q1、Q3；对契约 7 给出「维持／反转／仍待运行期」的明确结论）；e0302.md 文末追加增补节（Q2；能定稿就更新落码契约）；docs/EVIDENCE.md 的 E-0303、E-0302 行增补列 token；菜单台账新一轮（轮号按末轮顺延）；docs/TRACKS.md 的 TR-RENDER 菜单面前沿行。

撞面：零 crates/ 触碰。世界渲染取证窗（T2）在给 e0300.md 与世界渲染台账追加节，本窗不碰。

验证：零行为代码不跑全量；改了索引行就跑 evidence_index_format 套件并须绿，任务记录如实写聚焦口径。
```

## 总验收

- 取证窗（B1、B3、A）交付「可落码分支＋仍阻塞分支」，不堆 raw 数量；每条结论带地址或实值出处；查库记录里要有 docs/evidence/ 全文一路。
- 写码窗（M、W、B2）与盘点窗（S）交付实际 API、证据向量、行为边界与真实 test/build 输出。
- 总控核对：源数据单一（MDX 文件体只有 model.rs 一套读取器）、Pending 没被抹掉、测试输入不靠人工越过入口门、共享文档没有回退他窗的行。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
