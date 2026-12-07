# 后续并行开发提示词（2026-12-04 第十二批·瘦身版）

用途：由用户当面要求「分析开发进度输出后续可以并行的独立窗口开发提示词」生成（只读盘点，零开窗、零 REA job、零 War3.exe 启动）。用户复制到独立开发窗口或由控制器开窗。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。

**快照（2026-12-04 19:45–20:05 只读盘点）**：本机 main＝origin/main＝`09240c65`（已同步，零未推送）。工作树：`script_runtime/compiler.rs` 与 `script_runtime/compiler/{expr,lexer,stmt}.rs` 四个文件有未提交的纯 rustfmt 差异（+8/−12，归属不明，按他窗在途处理）；两份前批派工档（20261203、20261204b）未入库。最近一份完整全量读数＝`b9335194`（JASS-REALINT-W）：`./war3rs.ps1 test` EXIT=101（fail-fast 停在 WARP），`--no-fail-fast` 全量 363 块 3889 过／1 败，唯一红＝`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（part#13 4331≠4446；第 103 轮定因为 `45c1a4df` 证据驱动漂移，重钉待用户裁决），build EXIT=0。其后对局台账 R92–R95、菜单台账第 104–105 轮、单人 Play 接缝与两轮模块拆分（`2a09cd58`…`c1655c4c`）都只跑聚焦口径，**`09240c65` 没有完整全量读数**。桥级台账最近读数＝R95（ITEM2-W）：全表 1291 名＝ArmedOk 1157／ArmedReject 134／TableUnsupported 0（有臂≠行为闭合）。

前件＝`parallel-development-prompts-20261204b.md`（第十一批：RNG-SWAP-W／AIDRIVE-EV／REMAIN7-EV 三窗及候选池的 ITEM 消费窗、AIDRIVE 续接写码窗、REMAIN7 消费窗、PRE2 渲染器层消费、`tick_exec` 拆分均已收班）＋`parallel-development-prompts-20261203.md`（第十批：对局内总装窗当时与 LAN 子屏窗撞面暂缓（前两批称 LAN-INGAME-W，本批改名 LAN-ASSEMBLE-W——`e0325.md`「增补二消费认领（LAN-INGAME-W，2026-12-03）」指的是更早的 C9–C12 落码窗＝菜单台账第 99 轮，不是本窗）；其前置——LAN 子屏窗 `36a9ad72`、statString Q10 `ed1e6001`、Play 接缝 `6202978b`——现均已在 main，本批解禁）。**每窗先读 `.zcode/plans/dispatch-template.md`「窗口公共段」并照做**；下面每窗只写增量。

## 派工前须知（本节不贴给窗口）

| 窗 | 轨道·类型 | 主要文件面 | 开窗 |
|---|---|---|---|
| BOOLEXPR-EV | 对局线·取证 | `e0211.md`／`e0239.md` 增补、新探针与摘要 | ★ |
| UANIM-EV | 对局×渲染·取证 | 新 E-0332、`e0265／e0299／e0302.md` 消费注记 | ★ |
| FMOD-W | 对局线·写码 | `world_runtime/{softfloat.rs, ai/timer.rs, item/restock_timer.rs}`＋测试 | ★ |
| LAN-ASSEMBLE-W | 联机面·写码 | `menuflow/`、`netcmd/`、`world_entry/commands.rs`、`game_session/load.rs`、`bin/game_client/main.rs` | ★（须用户明示） |
| GATE-V | 验证·文档 | 隔离树全量读数；README／ARCHITECTURE／matrix／TRACKS 状态句 | ○ |
| SCENARIO-STOPMAP-W | 对局线·测试面 | `tests/stopmap/`、新测试 | ○ |

- **开窗顺序**：★ 四窗文件零交集，可同开，符合「并发≤4、每轨至多 1 个写码窗」（FMOD-W 在对局线，LAN-ASSEMBLE-W 在联机面）。两窗取证不碰 `crates/` 行为码，只跑 `evidence_index_format` 一套。两个写码窗建议错开启动（FMOD-W 小，先开；LAN-ASSEMBLE-W 待其进入测试阶段再开），避免共享 `target/` 争用；隔离树验证不在此限。○ 两窗零产品源码改动，任意时点可插入（同时开则超 4，由用户取舍）。
- **验证口径（用户 2026-12-04 令）**：写码窗一律聚焦口径（触及套件＋同域回归＋`cargo check --all-targets`＋rustfmt），不跑全量；完整全量门归 GATE-V 一窗在隔离树出数。
- **LAN-ASSEMBLE-W 属 P3 联机面**：2026-12-03 调度器规则「禁领运行期／P3／联网」仍有效，此窗须用户明示才开（控制器不代领）。它只做本机静态消费与 headless 测试，真实双机对版仍归他机或用户手动。暂不派时 ★ 位三窗并行即可。
- **待用户裁决（沿留，控制器与各窗均不代做）**：
  1. WARP part#13 重钉（菜单台账第 103 轮未决）——GATE-V 的读数会再出现这条红，未裁决前照实留。
  2. OPTIONS-ALIGN-W 未决①（菜单台账第 105 轮）：请用户核对原版入场是否无 tab 面板。
  3. 四个 `compiler*` 文件的未提交 rustfmt 差异归属不明——请确认是哪一窗的；落定前所有写码窗不碰这四个文件，候选池的 CAST 窗不开。
  4. U-S1：`script_runtime/unit_attrs_natives/q5_q6.rs` 的 `PlaceRandomUnit` 阈值折回撤除（`battle-rng-swap-20261204.md`「文件面外」）。
  5. `GetPlayerController` 缺省 0／5（`tick_exec.rs:807–815／:4188–4200`；E-0211 增补V 未决④）。
  6. K⑥ 摘要 §1「int 形参∧real 实参」与 raw 方向相反——勘误候选，可并入候选池 CAST-EV。
  7. `font_pixels_e0235::menu_tree_text_scale_bands` 的 zh 语料阈值（OPTIONS-ALIGN-W 未决③，平均字高 8.9＜9.0）。
  8. 派工档入库：20261203、20261204b 两份仍未入库，本份 20261204c 同问。
  9. 本机 War3.exe 运行口径（AGENTS.md 现行＝2026-11-13 15:58 条：窗口模式＋移出全部显示器＋只读探针；写内存／注入／挂起／改进程状态／终止仍禁止）——本批各窗都不需要启动原版；如需，逐班当面确认。
- **共享文档**：对局台账、`docs/EVIDENCE.md`、`docs/TRACKS.md` 会被多窗同时追加，各窗提交一律从 `git show HEAD:path` 出发只加本窗增量。

### BOOLEXPR-EV：对局线·取证（boolexpr 求值体 vt+0x78——带条件触发器与非空 filter 枚举的结构化停）

```text
你是 BOOLEXPR-EV 窗：纯取证，对局线——把 JASS boolexpr／condition 的求值链取证闭合。现状：产品 trigger_host.rs 只有 BoolExpr{Leaf,And,Or,Not} 的结构模型，求值走 EvalUnsupported＝「条件在档＝结构化停」——凡带条件的触发器求值、TriggerExecute 前置条件、以及非空 filter 的枚举类 native（script_runtime 下「vt+0x78」站约 33 处，以开工 grep 为准）全部结构化拒；E-0211 增补P／增补S 的 P②/P③/P④ 自 2026-11-14／16 登记起挂账至今。目标＝给「boolexpr 求值写码窗」一份可落码契约。任务记录=.zcode/plans/battle-boolexpr-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在当前 main 可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 查库先行（已有，引用不重取）：docs/evidence/e0211.md 增补P（M① FUN_6f278bb0 条件全量求值环＝AND/OR 双折无短路；FUN_6f279170 七槽跳表；FUN_6f039860＝CAgentPtr 单元解析＋对象+0x78 读；M⑤/M⑥ wrapper+0x24＝boolexpr；P② 未决原文给的解锁路线＝他机 dump 或 Ipse/Agile 类型子系统整面取证——本窗走后者，他机 dump 只写配方）、增补S（tag 全谱 bExp/bAnd/+bOr/bNot/+flt/tcnd；FUN_6f266f90 code 解析；创建链四址以摘要 e0211s-booltype.txt 为准——And=FUN_6f1da700／Or=0x6f1f17a0／Not=0x6f1f1600／Condition=FUN_6f1db5c0）、w25 增补（单条件求值＋算子取：子 [+0x24] code→vt+0x78()）与文末消费注记；docs/evidence/e0239.md（AGILE 类型注册表；未决①–⑥：0x6fbc5fb0 写站落在未定义区 0x6f036d64／0x6f032581、域对象 vt 槽3/槽17 借出体、P④ ctor、P②/P③ 运行期域；tag getters +tcnd 0x6f27a2c0／+trg 0x6f27a2e0）；摘要 evidence/summaries/e0211m-trigger.txt、e0211s-booltype.txt、e0239-boolgen.txt、e0278e-parity-gaps.txt。产品只读对照＝crates/war3/src/script_runtime/trigger_host.rs（FN_EVAL_LOOP=0x6f278bb0、FN_EVAL_AGGREGATOR=0x6f279170、FN_FIRE=0x6f27c020）与 script_runtime/tick_exec/native/collections.rs 三处 filter 站。被作废读法：AND/OR 短路求值（原版全量求值）。
- 要答：Q1 类型域与槽表——bExp／bAnd／+bOr／bNot／+flt／tcnd 各类的 vt 地址与 vt+0x78 求值体函数地址。优先静态路线（RTTI 类型描述符反查 vt；构造器与 tag getter 写入 vt 的指令；.rdata 全字节扫描以已知槽函数地址为锚反查槽表），写站确在未定义区的给「静态可得／仅运行期可得」逐类结论（负结论须两个独立通道，零站结论用全 .text 字节扫描并留脚本）。Q2 FUN_6f278bb0 逐句——条件数组遍历序、AND/OR 结果合成、空条件表返回值、Leaf（原生 code）调用约定、filter 上下文（FUN_6f039860）装载。Q3 各算子体——And／Or／Not／Condition 的 vt+0x78 体输入输出与子 boolexpr 递归调用。Q4 +flt（Filter）类求值体——GetFilterUnit 等读取的上下文对象布局、枚举回调的入栈出栈序、与 wrapper+0x24 的关系。Q5 与 TriggerEvaluate／TriggerExecute／TriggerAddCondition 原生入口的衔接（增补P 已有部分只引用）。Q6 验收向量——uc_emu32 真字节跑「真 boolexpr 对象＋真求值环」：原生 condition 替身返回 0/1 的全组合、两层嵌套 And/Or/Not，输出布尔结果与调用序；对象内存按静态布局自建并逐字段注明证据来源。运行期才可得的量只写只读探针配方（他机执行），本机不启动、不 attach。
- 红线（取证窗通用）：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道；零 crates/ 行为码；不改 trigger_host.rs／collections.rs 与既有测试，发现其与真字节不符只列勘误候选。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希，探针 --write 自检不过即拒写。
- 产出与文件面：docs/evidence/e0211.md 文末追加「增补（boolexpr 求值体）」（增补号按文末顺延）；docs/evidence/e0239.md 文末只追加对未决①–④的闭合或勘误候选；evidence/parsers/probe_e0211_boolexpr_*.py 与 evidence/summaries/e0211-boolexpr-*.txt（新文件）；对局台账文末追加一轮（轮号按末节顺延，提交前重取 HEAD）；docs/EVIDENCE.md 只改 E-0211、E-0239 两行；docs/TRACKS.md 只动 TR-BATTLE 自己那句。不碰 crates/、docs/evidence/e0265.md／e0299.md／e0302.md／e0332.md（UANIM-EV）、e0330.md（FMOD-W）、menuflow/／netcmd/／world_entry/／bin/game_client/（LAN-ASSEMBLE-W）、tests/stopmap/（SCENARIO-STOPMAP-W）、README.md／docs/ARCHITECTURE.md／docs/matrix.md（GATE-V）。
- 撞面与验证：多窗同时追加对局台账与 EVIDENCE.md——提交内容一律从 git show HEAD:path 出发只加本窗增量。改了索引行就跑 cargo test --workspace --test evidence_index_format 须绿；零行为代码不跑全量，任务记录如实写聚焦口径。
```

### UANIM-EV：对局×渲染·取证（对局实体的模型序列选择与每帧时间推进——E-0265 U-B）

```text
你是 UANIM-EV 窗：纯取证，对局线×世界渲染轨——把「单位动画态→模型序列→每帧时间推进」的对局实体路径取证闭合。现状：菜单路径已按 E-0302 落码（Skeleton::evaluate_in_sequence、全局序列钟、枢轴 T(−P)·W）；对局实体仍走旧整轨入口（render/entity_render.rs 文档头自述「不含枢轴差」，U-ER-1..4 沿留），E-0265 事实②的 U-B「模型侧序列选择（态值→序列名→段→采样核）」与 E-0299 事实⑤ U-B-3 均未消费。目标＝给「对局实体动画写码窗」一份可落码契约。证据号预分配 E-0332（当前索引最大号 E-0331；开工核对未被占，被占则让号顺延）。任务记录=.zcode/plans/battle-unit-anim-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在当前 main 可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 查库先行（已有，引用不重取）：docs/evidence/e0265.md 事实②（CUnit vt+0x8c＝FUN_6f67bb90 三参模型态设体：unit+0x2e0←p1，FUN_6f6a0ae0(&unit[0xb8], unit+0x2d8, p2)；vt+0x90＝FUN_6f675e90、vt+0x98＝FUN_6f6356e0；态设族七 callers；FUN_6f186590 状态变更分发器）与 U-B／U-C 原文；docs/evidence/e0299.md 事实⑤（态值→序列索引：node+0x58→kind 表→per-kind 0x8c 表；写方＝运行期域）；docs/evidence/e0282.md G/I/N（0x6f77 世界对象动画施加族：FUN_6f77a940、FUN_6f77cdd0、FUN_6f789c60、FUN_6f77a720 段插值核）；docs/evidence/e0302.md 全文（事实② SetSequence FUN_6f77b8e0、③加权随机挑选器、④时间推进 FUN_6f77a1e0、⑤钟源、⑥帧范围 FUN_6f78a090、⑬枢轴；沿留段「对局实体路径的键范围与枢轴归对局线另立契约」「对局线模型多用全局序列，落码前须清点首键时刻≠0 的轨」）；docs/evidence/e0318.md 动画 native 段（0x6f1f7280 共核 SetUnitAnimation／QueueUnitAnimation／SetUnitAnimationWithRarity；SetUnitAnimationByIndex→0x6f6a0ad0→0x6f186820；AddUnitAnimationProperties 词表 0x6f965c00→0x6f64c440／0x6f6776c0）。产品只读对照＝render/entity_render.rs（first_loop_sequence 入口、U-ER-1..4）、render/anima.rs、render/model3d/animation.rs。
- 要答：Q1 序列选择链——FUN_6f67bb90 及其下游如何由动画态得到序列索引／序列名并写到 unit+0x2e0（取值来源、查找表、找不到时的回退）；FUN_6f6a0ae0 内部按名还是按索引；node+0x58→kind 表→0x8c 表的静态可读部分逐项列出，运行期写方只写配方。Q2 时间推进——对局路径每帧推进哪个钟（全局序列钟还是每对象钟）、FUN_6f77a1e0 步长来源（GameTick 帧时长）、与 E-0302 事实④⑤的异同。Q3 段范围——首键时刻≠0 的轨、FUN_6f78a090 帧范围、非循环序列结束时的处置（停末帧或切回哪一序列，按证据）。Q4 枢轴与变换——对局路径是否同菜单路径 T(−P)·W。Q5 JASS 动画 native（e0318 在档地址）到 Q1 设体的衔接与 Rarity 取值分流。Q6 验收向量——uc_emu32 真字节跑「给定态值→序列索引」与「给定序列与时刻→一帧采样」的位级向量，标明哪些步骤在静态／仿真台闭合、哪些须运行期；真实模型文件取自 testdata 安装目录并记源文件哈希与 MPQ 内路径。动画态谱只按证据列，不凭游戏经验补名。
- 红线（取证窗通用）：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道；不解释读数、不做视觉判读；零 crates/ 行为码。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希，探针 --write 自检不过即拒写。
- 产出与文件面：新建 docs/evidence/e0332.md（登记格式见 docs/EVIDENCE.md「登记格式」，索引行守字数纪律）；evidence/parsers/probe_e0332_*.py、evidence/summaries/e0332-*.txt；e0265.md／e0299.md／e0302.md 只在文末追加消费注记指向 E-0332（原文不删）；对局台账文末追加一轮（U-B 归对局线，轮号按末节顺延）；worldrender-parity-ledger.md 文末只追加一行互指（不重复叙事）；docs/EVIDENCE.md 新增 E-0332 行并改 E-0265／E-0299／E-0302 行增补列 token；docs/TRACKS.md 只动 TR-BATTLE／TR-RENDER 自己那几句。不碰 crates/、docs/evidence/e0211.md／e0239.md（BOOLEXPR-EV）、e0330.md（FMOD-W）、menuflow/／netcmd/／world_entry/／bin/game_client/（LAN-ASSEMBLE-W）、tests/stopmap/、README.md／docs/ARCHITECTURE.md／docs/matrix.md（GATE-V）。
- 撞面与验证：多窗同时追加对局台账与 EVIDENCE.md——提交内容一律从 git show HEAD:path 出发只加本窗增量。改了索引行就跑 cargo test --workspace --test evidence_index_format 须绿；零行为代码不跑全量，任务记录如实写聚焦口径。
```

### FMOD-W：对局线·写码（E-0330 增补三纯消费：软 fmod 核落码＋AI 定时余量与整倍数微段＋物品补货尾段）

```text
你是 FMOD-W 窗：纯消费写码，对局线——按 docs/evidence/e0330.md 增补三把 FUN_6f053df0 软 fmod 核转录落码，并替换两处消费点：AI 定时器余量（销 U-AIC1）与物品补货计时尾段（I24）。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-fmod-w-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在当前 main 可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 权威面：docs/evidence/e0330.md 增补三全文（提交 67ac4014）——§1 函数契约与五个子体、§2 12 ulp 归因、§3 验收向量谱、§4 CAgentTimer 分段/到期契约 5 条、§5 消费口径、§6 未决。摘要＝evidence/summaries/e0330-fmod-vectors.txt（64/64，内容 sha256=54118730…）；探针＝evidence/parsers/probe_e0330_fmod.py。被作废读法：world_runtime/ai/timer.rs:123 一带的 soft_sub(dur, soft_mul(chunks,120)) 余量复算（得 0x41280000，真值 0x4128000c）；E-0330 增补二 G2「floor(dur/120.0f)」改述（定谳＝int(dur) 截断后 idiv 120）；world_runtime/item/restock_timer.rs:41 split_chunks 的 IEEE fmod。
- 范围：(a) world_runtime/softfloat.rs 新增软 fmod——按 §1 模型（|y|→soft_rcp→soft_mul→frac〔FUN_6f053b30：e<0 直返／e≥23 返 0／位掩码＋soft_sub〕→soft_mul→单次夹回双臂），soft_rcp 已在同模块在库则复用，不重复转录表、不新增对 script_runtime 的依赖；f32→i32 截断转换如需一并转录。(b) world_runtime/ai/timer.rs——tail 改软 fmod；补 §4 第 5 条：整倍数时长（tail=+0.0）两次到期后走排余臂排 0.0001f 微段，再一次到期才 fire；§4 第 3 条的负 dur（<−120，T4 已钉）按原文「显式拒绝或按原样认知」二选一，在任务记录写明选哪个及依据，不静默。(c) world_runtime/item/restock_timer.rs——split_chunks 的 tail 同核；E-0309 增补五事实五的 Arm/Cancel/GetRemaining 契约不变；restock_timer.rs:169 的 IEEE fmod 契约测试与 Q5-TMR-LONG-250.5 的 tail 钉值改 0x4128000c（依据＝增补三 §3 核钉，逐处注明）。(d) 运动域 normalize_facing（E-0250 事实AV）与 E-0328 fmod 128 站：增补三 §5 判「无改」，本窗不动；若发现其读法与软 fmod 在 Q4c／SetBlightPoint 向量上不一致，只在任务记录列勘误候选。
- 红线：先写测试后写行为码；预期值从摘要机械取（不手抄）；f32 常数按值定义、位型只进断言；§6 未决①（NaN/Inf 输入域）不填行为；既有向量全保持，被证据推翻的旧锚（R90 的 12 ulp 偏差钉等）逐处注明依据；超 1000 行文件新增逻辑落子模块。
- 验收来源：增补三 §3 向量谱（72 条位级向量）＋§4 契约 5 条（T2 整倍数到期实测）＋E-0309 增补五 Q5-TMR 组。
- 文件面：crates/war3/src/world_runtime/softfloat.rs、world_runtime/ai/timer.rs、world_runtime/item/restock_timer.rs；测试＝tests/battle_ai_e0330.rs、battle_ai_drive_e0330.rs、battle_ai_drive_corpus_e0330.rs、game_client_ai_g12_e0330.rs、tests/battle_item_e0309/*（grep split_chunks／AgentTimer／restock 取全）＋新测试文件；证据侧只在 e0330.md／e0309.md 文末追加消费注记。不碰 script_runtime/（含四个 compiler* 文件的未提交改动）、motion_*、terrain_widget、menuflow/、netcmd/、world_entry/、render/、bin/、trigger_host.rs、collections.rs。
- 撞面与验证：与 LAN-ASSEMBLE-W 并行（轨道与源码面不相交）。按用户 2026-12-04 令聚焦口径，不跑全量：定向套件（新测试＋上述同域）＋cargo check --workspace --all-targets＋单文件 rustfmt；共享 target/ 争用时改隔离树跑（git archive 最新 main＋本窗文件，独立 target，testdata 用 Junction）并注明基准；任务记录写「聚焦口径，全量归 GATE-V」。提交只用 python -I scripts/window_stage.py commit 并圈定本窗文件；对局台账文末追加一轮（R95 之后顺延，提交前重取 HEAD），EVIDENCE.md 只改 E-0330／E-0309 两行，TRACKS.md 只动 TR-BATTLE 自己那句。
```

### LAN-ASSEMBLE-W：联机面·写码（对局内总装：LanIngameEvent→命令泵→对局世界）

```text
你是 LAN-ASSEMBLE-W 窗（即第十批、第十一批候选池所称的 LAN-INGAME-W 对局内总装；docs/evidence/e0325.md 的「增补二消费认领（LAN-INGAME-W，2026-12-03）」是更早的 C9–C12 落码窗＝菜单台账第 99 轮，不是本窗）：纯消费写码，联机面——对局内总装：把 menuflow::lan_net 的对局内事件通道接进产品。现状：LanIngameEvent::{MapDownloadComplete, InGameReady, TurnReceived, TurnMerged, Kicked, LeaveReason, LagTimeout} 只在 lan_net.rs 内产生，take_ingame_events（lan_net.rs:310）全仓只有测试调用，零生产消费方。前置已全部落库：LAN 子屏消费窗（菜单第 104 轮，36a9ad72）、statString Q10（ed1e6001）、单人 Play 生产断点刀（6202978b，MenuExit::Play→LoadSession::from_play_request→WorldEntryChain）；第十批的「与 AI-DRIVE-W 互斥」已解除。零 REA job、零 War3.exe 启动（自产 game_client headless 可跑；双实例回环 e2e 沿 menu_lan_ingame_e0325 先例）。任务记录=.zcode/plans/lan-ingame-assemble-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在当前 main 可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 权威面：docs/evidence/e0325.md 增补二（事实⑦–⑩、契约 C9–C12、未决①–⑦）；任务记录 .zcode/plans/lan-ingame-consume-e0325-20261203.md 的「勘正」「未决项」「实现范围」三节；命令泵权威＝E-0210 事实②（68 行泵分支）＋E-0178 H3＋E-0219 定谳②（消费先例＝tests/netcmd_pump_e0210_e0178.rs，其 use 行即泵实现入口）；屏 11 Start 交接＝C12（Host Router 角色、Client 状态机 5→6→7、0x0C/0x48 载荷按泵批次 [sender u8][len u16][cmd_stream] 解包）；Play 接缝＝.zcode/plans/menu-play-seam-20261204.md「证据契约要点」与「未决项」两节——未决②（adv_flags 世界相位消费未证）不猜，保留显式 Pending。未决①（ACK 归并体）、④（0x10/0x11 lag 投票载荷）、⑦（出站 0x26 tick 装填站）一律不猜——接口参数化处保留显式 Pending。
- 要做：①消费站——屏 11 Start 后把 take_ingame_events 接到对局会话（谁持有、何时轮询，按 C12 状态机与 menuflow/runtime.rs 现有 lan_net 装配先例）；②TurnReceived／TurnMerged→命令泵——解包出的 TurnActionRecord（glue/w3gs/turn.rs）走泵现有的实时门与分发流（fire／抑制／退整包／观察者语义复用，不另造分发；world_entry/commands.rs 的 push_command_record 等既有入口优先）；③InGameReady→进对局世界（沿单人 Start 的 LoadSession→WorldEntryChain 先例）；④Kicked／LeaveReason／LagTimeout→退出对局（回哪一屏无证据则登记，不猜）；⑤e2e——把 menu_lan_ingame_e0325 的双实例回环从「锁步帧互收」延到「命令进泵→世界可见结果」。
- 红线：先写测试后写行为码；未决面不结构化；不改 lan_net.rs 既有线协议编解码与 LanNetEvent；多人标志位按证据，无证据不置位。
- 文件面：menuflow/runtime.rs、menuflow/assemble.rs、menuflow.rs、menuflow/lan_net.rs（仅消费所需的只读访问器）、netcmd/ 命令泵模块、world_entry/commands.rs、game_session/load.rs、bin/game_client/main.rs 的对局入口装配处；测试落 menu_lan_ingame_e0325.rs 扩展或新文件。不碰 render/、world_runtime/（缺接口则登记给对局线；FMOD-W 在改 softfloat.rs、ai/timer.rs、item/restock_timer.rs）、script_runtime/（含四个 compiler* 文件的未提交改动）、glue/w3gs*.rs 协议编解码（含拆分后的 tcp／udp／turn／stat_string，只读引用）。menuflow 六个超千行文件（CODE_AUDIT「第二轮沿留」）归本窗文件面：只做增量，拆分留候选池 SPLIT3-W。
- 验证基线：与 FMOD-W 并行。按用户 2026-12-04 令聚焦口径，不跑全量：定向套件（menu_lan_ingame_e0325、netcmd_e0210／netcmd_pump_e0210_e0178／netcmd_pump_slots_e0210、menuflow lib 用例、game_client_menu／game_client_entry）＋cargo check --workspace --all-targets＋单文件 rustfmt；共享 target/ 争用时改隔离树跑并注明基准；任务记录写「聚焦口径，全量归 GATE-V」。提交只用 python -I scripts/window_stage.py commit 并圈定本窗文件；证据侧只在 e0325.md 文末追加消费注记；菜单台账文末追加一轮（第 105 轮之后顺延，提交前重取 HEAD），EVIDENCE.md 只改 E-0325 行，TRACKS.md 只动联机面自己那句。
```

### GATE-V：验证·文档（隔离树全量门＋状态文档对齐；零 `crates/` 改动）

```text
你是 GATE-V 窗：验证与文档账目窗——在隔离树对当前 main 出一份完整全量门读数，并把冷文档里已陈旧的状态句对齐到实测。零 crates/ 改动（含测试）、零取证、零 War3.exe 启动。任务记录=.zcode/plans/gate-v-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 为什么开：最近一份完整全量读数停在 b9335194（363 块 3889 过／1 败，build EXIT=0）；其后对局台账 R92–R95、菜单台账第 104–105 轮、Play 接缝与两轮模块拆分都只跑聚焦口径，09240c65 没有完整读数。多窗并行期各写码窗按用户令不跑全量，全量归本窗。
- 做什么：(a) 隔离树出数——git archive 开工时的最新 main（记提交号）到 .local/ 下，独立 CARGO_TARGET_DIR，testdata 用 Junction；先 ./war3rs.ps1 build 记 EXIT 码，再跑 cargo test --workspace --no-fail-fast（管道会吞退出码，须重定向落盘再读）；报块数、通过／失败数、逐条红。红集与 b9335194 基线逐套件对账：预期红＝menu_panel_alpha_fix_e0307 WARP part#13（4331≠4446，第 103 轮已定因，重钉待用户裁决，照实留不重钉）；新增红逐条归因到提交，只登记不代改。(b) 桥级台账读数——从 native_coverage_audit_e0211 的实际输出抄全表与 common.j 分项，不手算，并记该测试文件现有例数。(c) 文档对齐（只改状态句，逐句注明来源提交或门输出；行号以开工时为准）：README.md:12 的 12a61a17 读数（common.j 1160 名／有臂 1120／TableUnsupported 40）→(b) 实测；docs/ARCHITECTURE.md §5:117「现有 14 例」→实测例数，§7:157 全表读数→实测，§7:159「AI 线程驱动路径产品侧未接线」→已由 R90（b0b7037d／aedd92ca）接线，改述并带 U-AIC2／U-AIC3／U-AIC4 沿留；docs/matrix.md:291 台账口径句同步；docs/TRACKS.md 只动状态句——TR-BATTLE 总览行仍是 R43 快照→按对局台账 R95 末节改述，TR-RENDER／TR-ASSET 前沿行「下一刀＝…E-0326 未决②」→未决②已在渲染器层消费（e0326.md 消费注记三），改述并带运行时挂载沿留。
- 红线：不改任何 crates/ 文件（含测试与断言）；不改证据详情档事实正文；不动 docs/EVIDENCE.md 索引行与四本台账（多窗在追加）；docs/PROJECT.md「没有任何功能面通过原版一致性验收」结论句不动，其核对日期句待本窗全量读数出来后一并更新；数字一律来自落盘输出，保留的历史读数必须带提交号；WARP 等待裁决项不处置。
- 文件面：README.md、docs/ARCHITECTURE.md、docs/matrix.md、docs/TRACKS.md（仅上述状态句）、docs/PROJECT.md（仅核对日期句）、新任务记录；读数与日志落 .local/gate-v-<日期>/（收尾按 AGENTS.md 清理可再生中间件，保留读数文件）。不碰 crates/、docs/EVIDENCE.md、四本台账、docs/evidence/。
- 撞面与验证：与其余五窗零文件交集（TRACKS.md 各窗各改自己那句，提交前重取 HEAD）。冷编耗时长且多窗并行——LNK1104 与冷编时间按项目记忆 war3rs-build-test-timing-20261116 处理；提交只用 python -I scripts/window_stage.py commit。
```

### SCENARIO-STOPMAP-W：对局线·测试面（场景驱动停点探测；只加测试）

```text
你是 SCENARIO-STOPMAP-W 窗：对局线测试面——在停点盘点之上加「场景驱动」探测，只加测试与盘点表，零产品源码改动。现状：.zcode/plans/stopmap-g12-rewire-20261204.md 长跑 24000 帧读数里 base 两图 0 停点行、comp 两图 1508／1509 行全是 D-NOTE ThreadStep（AI Sleep 挂起循环）——现有场景不下发任何指令，停点表探不到更深处的结构化停（Pending／Unsupported／VmError／EvalUnsupported）；另有 R92 留账「classify.rs 未收 ThreadStep 行＝UNCLASSIFIED」与 select.rs A-UNDRIVEN 描述行未同步。任务记录=.zcode/plans/stopmap-scenario-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 权威面：.zcode/plans/stopmap-g12-rewire-20261204.md 全文（证据契约 W1–W5、两份基线读数、未决项）；tests/stopmap/{lane,classify,select,report,table,check}.rs 现行规则；tests/melee_stopmap_e0269.rs；公开入口＝world_entry/commands.rs 的 feed_input／submit_unit_order／push_command_record（选择族 0x16/0x17 不提供编码——场景设计绕开，不伪造）与已武装的 JASS native。
- 要做：① classify.rs 补 ThreadStep 归类并同步 select.rs 描述行——按 R90 已落地的 select.rs 规则与 R92 未决项原文，不改选行规则；② 新增场景族（落 tests/stopmap/ 或 tests/stopmap_scenario_*.rs）：只走公开入口设计若干脚本化场景（例：对单位下发 move／attack 指令后跑 N 帧；JASS 注册触发器事件后触发；创建并使用物品；建造与采集）——每个场景记录走到第几帧、首个结构化停的类型与源位置、归类（证据已有待消费／证据空洞／他机运行期）；场景清单先写进任务记录再动手，拿不准入口有无证据支撑的不写场景；③ 停点表追加到任务记录，并对对局台账文末追加一轮。
- 红线：零 crates/war3/src 改动；不新增测试专用后门；不为变绿改断言；语料测试在地图缺席时 skip；不改既有 stopmap 用例的预期。
- 文件面：crates/war3/tests/stopmap/（含 classify.rs、select.rs 描述行）、新测试文件、对局台账文末一轮、任务记录。不碰 crates/war3/src/（FMOD-W／LAN-ASSEMBLE-W 在途）、docs/EVIDENCE.md、证据详情档。
- 撞面与验证：定向套件（melee_stopmap_e0269＋新用例）＋cargo check --workspace --all-targets＋单文件 rustfmt；不跑全量（归 GATE-V）。R92 的推送门教训：场景若依赖别的窗在途未落库的改动，本窗不推送——只在已提交基线上出读数。
```

## 候选池（不同时铺开，按需取用）

- **BOOLEXPR-W**（对局线写码）：BOOLEXPR-EV 收班后开；文件面 `script_runtime/trigger_host.rs`、`script_runtime/tick_exec/native/collections.rs` 及各「vt+0x78」站；与 CAST-W 同属 `script_runtime` 文件面，两窗串行。
- **ENTANIM-W**（对局×渲染写码）：UANIM-EV 收班后开；文件面 `render/entity_render.rs`、`render/anima*`、`render/model3d/animation.rs`。
- **CAST-EV／CAST-W**（JASS 隐式 int→real）：`.zcode/plans/jass-realint-literal-20261204.md` 未决①——函数实参／返回值／任意表达式的隐式转换（共享 VM 0x17 臂或编译器 call/return 插发射；K⑥ 的 FUN_6f7e9510 NodeCast emit、FUN_6f053b90 int→f32 在档）；顺带消化 `script_runtime/ai_natives/mod.rs` 的 `real_arg` 归一 workaround（非证据式）与 `expr.rs::int_to_f32_bits` 的编译期折叠；前置＝四个 `compiler*` 文件归属落定。ERRATA 小件可并入（K⑥ 摘要 §1 方向勘误、`FUN_6f7e87b0` 插体转录、blizzard.j 负整→real 源行指认）。
- **TEXTMEASURE-W**（菜单线写码）：OPTIONS-ALIGN-W 未决⑥（其余自适应文本屏 `text_measurer=None` 估测→同族接线）与⑦（下拉框标题／编辑框文字不出字）；前置＝LAN-ASSEMBLE-W 收班（同 `menuflow/` 文件面）；需取证的项转 FONT-METRIC-EV。
- **SPLIT3-W**（第三轮模块拆分）：10 个归属在途窗口的超千行文件（menuflow 六个、`render/particle2.rs`、`script_runtime/item_natives.rs`、`world_runtime/item/{shop,inventory}.rs`）；前置＝对应写码窗全部收班；工具复用 `.local/split-modules-20261204/`。
- **LAN-TAIL-EV**（联机面取证，须用户明示）：`.zcode/plans/lan-statstring-q10-20261204.md` 未决①–⑧（statString 尾 1B 编码端取值来源 0x6f841bf0、解码尾门 0x6f84284f..0x6f8428b5、存档局支 0x6f1bb0f0／0x6f22fb40／0x6f1c62b0、入房客机端旗标）＋Play 接缝未决②（adv_flags 世界相位消费）、④（引擎侧偏好转相对路径的 Storm 解析域，E-0048）。
- **ITEM3-EV**（对局线取证）：ITEM2-W 未决 U-I5（CItem_InitFromType）、U-I6（AInv_UsePowerup、AInv_IsFull/CanPowerup/0x6f6528a0）、U-I11（物品事件 wrapper 填充体）、U-I20（0x6f02f3f0→0x6f042110 格网遍历序）、'AAsp' 派生类链、0x6f6a1230 变色呈现臂、订单载荷 COrderTarget.obj（U-S19 同谱系）；可并入 REMAIN7-W 未决 U-W2（`FUN_6f727660(deform,col,row)` 多条目叠加口径）。
- **PRELOAD-EV**（TR-STORM 取证）：E-0221 余项（PreloadGenEnd 落盘格式与 CPreloadManager 方法族）——TRACKS 明写「下一刀＝取证」。
- **AI3-EV**（对局线取证）：U-AIC3（EvalHeroSkill 上游 0x6f88e230）、U-AIC4（0xd01c2 敌基地扫描／自杀定时，CAiPlayer+0x6c）、U-AIC2（CAiThread 存档面）；并第十批列过的 U-AI 深体各址。
- **FONT-METRIC-EV**（菜单线取证）：e0224 新未决 i／j／k（水平左沿 pen 与 pen+bearing_x；H 装载点 +0xa4/+0xa8 的 OUTLINE 差 2；出结构 [7]/[8] 与 A/B）、g 沿留、整格缩放 s=L/fontpx 的真档锚、装饰性 ±0.5 设备带角偏置（DAT_6fbbd388..398）。
- **PRE2-WORLD-W**（世界渲染写码）：E-0326 PRE2 在对局模型的运行时挂载／步进（`render/model3d/particles.rs` 的 attach_particles2／step_particles2 目前只有菜单在窗路径 `menuflow/window.rs` 调用）；文件面 `render/world_scene.rs`、`render/frame3d.rs`、`bin/game_client/{headless,windowed}.rs`；前置＝LAN-ASSEMBLE-W 收班（`bin/game_client/` 同目录）。
- **RNG2-EV**（对局线取证）：E-0253 增补二候选池第 7 条——引擎 45 流与开局补料（U-R1；`battle-rng-swap-20261204.md` 未决）。

## 总验收

- ★ 四窗收班：E-0211 增补（boolexpr 求值体）与 E-0332 在库、`evidence_index_format` 绿、两取证窗交「可落码分支＋仍阻塞分支」＋执行台对拍记录＋双跑同哈希；FMOD-W 交软 fmod 对 E-0330 §3 向量的位级对拍结果（全等或逐条列差异）、U-AIC1 销案、实际定向测试与 `cargo check` 输出；LAN-ASSEMBLE-W 交 `take_ingame_events` 的生产调用方、注入 `TurnReceived`→命令泵→世界 tick 的 headless 测试、仍为 Pending 的未决面清单。
- GATE-V 交开工时 main 的完整全量读数（块数、过败、逐条红与归因）与 `./war3rs.ps1 build` EXIT 码；红集相对 `b9335194` 基线无未归因新红，或新红逐条已登记归属。
- SCENARIO-STOPMAP-W 交可复跑的场景停点表，ThreadStep 行不再 UNCLASSIFIED。
- 总控核对：Pending 没被抹、共享文档没有回退他窗的行、台账无重号、`evidence_index_format` 绿；任何一窗未取得证据不得宣称还原完成，`docs/PROJECT.md` 的原版一致性验收口径不变。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
