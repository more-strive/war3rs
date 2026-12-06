# 后续并行开发提示词（2026-12-05 第十批）

> **开窗请用第十一批 `parallel-development-prompts-20261205b.md`，不要再从本档复制任务书。**（2026-12-05 13:58 核）本档五窗现状：M-TEXT-W、BOOLEXPR-W 已按本档收班（`02ddab12`／`f6e41eac`）；UANIM-W 13:50 已开工在途（给它的补充句在第十一批文件头）；GATE-W 作废——12:15 用户令「多窗口开发不要全量跑」（`07ec75a9`）禁掉它的全量门，本档各窗「验证」段里「正式数走隔离树跑全量」「对 GATE-W 读数对账」的句子同样作废。本档其余内容保留作第十批的记录与候选池。

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `E:\MigratedData\WorkCode\CodeGame\war3rs`（旧派工档写的 `d:\code\GameCode\war3rs` 是另一台机器的路径）。**快照：origin/main＝本机 main＝`4b94aef2`（2026-12-05 04:48，已同步），工作树净（仅本派工档未入库）。代码面最新 `crates/` 提交＝`4b7ef8a9`（12-04 21:47，背景相机 aspect），其后两笔纯文档（`6901c9f6` E-0211 增补Z、`4b94aef2` E-0332）。最近全量门＝GATE-V 隔离树 `70213a2f`＝365 块 3923 passed／1 failed／0 ignored、build EXIT=0；其后五笔代码提交（`3b2e1d48`／`094dd23c`／`b8ee034b`／`2b321d66`／`4b7ef8a9`）均为聚焦口径，HEAD 全量门无读数。**

前件＝`parallel-development-prompts-20261201b.md`（第九批：M9／B7／W10 三窗均已收班）。第九批之后四天的推进：菜单线到第 105 轮（LAN 四屏＋子屏、Options 对齐、单人 Play→世界相位接通、用户 12-04 实测四缺陷修复）；对局线到 R98（13 个新 E-ID 取证并消费、全表 TableUnsupported 归零、AI 线程驱动、FMOD 换核，以及 R97／R98 两份刚交出的待消费契约）；世界渲染线到 w44⑱（静态面收口）。**每窗先读 `.zcode/plans/dispatch-template.md`「窗口公共段」并照做**；下面每窗只写增量。

## 各线现状（派工依据；逐句可在所指台账与证据档核对）

| 线 | 现状（2026-12-05） | 下一刀性质 |
|---|---|---|
| 启动链／窗口／偏好／FDF／Storm／存档／音频 | 静态面全落码，写码队列空；余项＝运行期面或低优取证（TRACKS 各节「可写刀：—」） | 本批无窗 |
| 菜单 TR-GLUE | 24 屏处置矩阵已绿；单人四子页／Skirmish／Campaign／自定义／Options／LAN 四屏＋子屏全部落码；单人 Play→世界相位 headless 接通（`6202978b`）；用户 12-04 实测四缺陷已修（SP 返回链／拉伸／世界黑屏／背景 aspect）；像素面最近回执＝11-28「现在很好了」 | 写码：文字出字与对齐收尾（本批 M-TEXT-W）；取证：装载屏逐帧耦合等（候选池） |
| 世界渲染／资产 | 静态面收口：`GEOSET_UNSUPPORTED` 恰 5 项（`render/terrain_geoset.rs:232–238`，全为运行期／像素／负写方边界） | 仅运行期 J6／桥热复采——本批无窗 |
| 对局 JASS／规则 | 全表 1291 名有臂（ArmedOk 1157／ArmedReject 134／TableUnsupported 0）；AI 线程驱动、寻路、生产、英雄／物品／技能落码；**两份新契约零落码**：E-0332（单位动画链，索引「未开发」）、E-0211 增补Z（boolexpr 求值，产品仍「条件在档＝结构化停」） | 写码：UANIM-W、BOOLEXPR-W（本批） |
| 对局 HUD／输入／录像／结算 | 多数「落码待验」；证据洞＝资源栏累加域（E-0209 未决①）、血条发射体（E-0264 未决①）、小地图／肖像无专档、命令卡点击→订单换算与框选写入链（E-0262 未决 1–4）、对局内热键面（索引无专行）、录像 0x10/0x22 记录体 schema（E-0214 未决①） | 取证：HUD-EV（本批可加开）＋候选池 |
| 验证 | 全量门最近读数的基点落后五笔代码提交；本机工具链 1.99.1、GATE-V 读数出自另一台机器 | GATE-W（本批） |
| 总验收 | 仍无任何功能面通过原版一致性验收（PROJECT 状态行，结论未变） | — |

## 派工前须知（本节不贴给窗口）

1. **本派工档未入库**。按 `3b38219c`／`dfc5bccd` 先例可自行提交，或随首个收班窗一并入库。
2. **模板记忆文件在本机不存在**：`dispatch-template.md`「开工 1」要求窗口读记忆 `war3rs-window-common-prompt`，其路径在 `war3rs-c77917f49ec1234c` 记忆目录；本机记忆目录是 `war3rs-bee2c3fd190aabcd`，没有这个文件，照原文开窗会停在「找不到就报告用户」。本批每窗任务书里已写「本机替代句」（以 AGENTS.md／COLLABORATION.md／evidence/README.md／EVIDENCE 登记格式＋本机记忆里的多窗协作条目为公共纪律）。两条路选一：(a) 认可替代句，照本档开窗；(b) 从另一台机器把 `war3rs-window-common-prompt.md` 拷到本机记忆目录，再把各窗的替代句删回模板原句。
3. **HEAD 全量门无读数**：GATE-V 读数基点是 `70213a2f`，之后五笔代码提交都只做了聚焦验证（其中 `b8ee034b` 把 `UI_SCALE` 常量改成了方法并动了 `menuflow/` 下 11 个源文件与 2 个测试文件；`2b321d66` 改了世界相位窗口适配器序）。建议 GATE-W 最先开或与写码窗同开。
4. **本机取证环境缺一件**：`python -I evidence/parsers/uc_emu32.py --selftest` 在本机报 `ModuleNotFoundError: unicorn`（capstone 5.0.7 在；`.local/pylib` 不存在）。本批四个主窗都不需要 unicorn；只有加开取证窗（HUD-EV）前须先 `pip install --target .local/pylib unicorn==2.1.4`（证据档钉值版本）并过 `--selftest`。装不上就把取证窗放到另一台机器。我没有代装。
5. **读数保留件多数不在本机**：`.local/gate-v-20261204/`（`parse_gate.py`）、`.local/options-fix-20261204/`（离屏驱动与确定性读数工场）、`.local/fmod-w-20261204/` 都不在这台机器的 `.local/` 下。相关窗的任务书已写「不在则按任务记录重写同类脚本」。
6. **需你裁决（都不挡本批开窗，但相关窗会照「留红不重钉／不改默认」处理）**：
   - e0307 part#13 重钉值与逐像素计数钉的跨适配器口径（菜单台账第 103 轮：首坏提交 `45c1a4df`＝TEXS.flags 证据化；WARP 读 4331、硬件适配器读 4332，旧钉 4446）。
   - 选项页入场是否显示 tab 面板（第 105 轮问题①：证据链定谳原版入场即无面板，产品不改默认，请在原版核对）。
   - `GetPlayerController` 读序缺省（R87 派刀③；`PlayerSlotRecord.controller` 缺省 0 与文档缺省 5 不一致，E-0211 增补V 未决④）——裁完才开对应写码刀。
   - 运行期只读探针是否在本机执行（kind 实值六条／E-0332 未决④／运动线最小 2 项等）：口径见 AGENTS.md 2026-11-13 15:58 令（窗口模式＋离屏＋只读原语），每次执行须你明示批准。
   - 首帧 dump 非确定与取帧口径（TR-HARNESS 三项，沿旧未裁）。
7. **并行约束（为什么这样分）**：
   - 三个写码窗同改 `crates/war3`，文件面零交集（各窗「文件面」里互列了不碰清单）：UANIM-W＝`world_runtime/unit_attrs`＋新 `world_runtime/unit_anim`＋`script_runtime/unit_attrs_natives`＋`render/entity_render.rs`／`render/model3d/animation.rs` 的旧承载支；BOOLEXPR-W＝`script_runtime/trigger_host.rs`＋`tick_exec`＋`world_runtime/player_trig_geom`；M-TEXT-W＝`menuflow` 文字接线＋`render/atlas*`＋`render/frameui`。cargo 构建锁串行属正常，对方半成品会让你的 check／test 报不属于自己的错——正式数一律走隔离树。
   - 台账：UANIM-W 与 BOOLEXPR-W 同在对局台账（现末节 R98）。台账只在收班时文末追加，追加前重读末节，轮号按先落提交保号、后到让号；求稳就两窗错峰收班，或先开 UANIM-W、收班后再开 BOOLEXPR-W。M-TEXT-W 独占菜单台账（现末节第 105 轮）。GATE-W 不占轮号。
   - GATE-W 零 `crates/` 触碰、隔离树验证，与三个写码窗零撞面；它读的是干净 HEAD，写码窗隔离树叠了自己的文件——写码窗对账时记得这一差。
   - 共享文档只有 `docs/EVIDENCE.md`（不同行）与 `docs/TRACKS.md`（不同句）；提交前重取 HEAD，只改自己那句。

## 第十批（现行；四窗可同时开，第五窗可加开）

### UANIM-W：对局线·写码（消费 E-0332 落码契约 1–8；先落契约 9 两处修正）

```text
你是 UANIM-W 窗：纯消费写码，对局线——消费 docs/evidence/e0332.md「落码契约」第 1–8 条（先落第 9 条的两处修正）：单位动画链＝标签词表与两套分词→媒体记录→请求与请求环→选序→序列初始化→每帧推进与队尾→全局钟→采样输入→引擎侧请求方与 JASS 桥映射。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-unit-anim-consume-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。本机替代：公共段「开工 1」所指记忆文件 war3rs-window-common-prompt 在本机不存在——不要为此停工，也不要凭印象补纪律；公共纪律以 AGENTS.md、docs/COLLABORATION.md、evidence/README.md、docs/EVIDENCE.md「登记格式」为准并照做，另读本机记忆目录 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-bee2c3fd190aabcd\memory\ 下的 parallel-window-coordination-gotchas.md、shared-doc-blob-eol-window-stage-trap.md、war3rs-window-m-test-race-traps.md、python-heredoc-edit-gotchas.md。仓库根＝E:\MigratedData\WorkCode\CodeGame\war3rs；构建环境以本机实跑为准。

- 权威面：e0332.md 全文——事实①–⑫、问句答案 Q1–Q6、落码契约 1–9（逐字照办）、验收向量表与 H4 位型表、闭合口径表（静态／仿真台已闭 vs 须运行期）、勘误候选 1–10、未决 1–8。上游只引不重取：e0306.md 事实⑲⑳㉑（候选匹配／权重与选序／非循环队列终态与 0x1000000 滞留标）、e0302.md 事实①②④⑪⑫⑳㉔㉕㉖与第 56／57／61 轮修订落码契约（采样核）、e0276.md、e0318.md ⑨（动画 native 族）。被作废的读法不得作前提：E-0299 事实⑤「态值→kind 表→0x8c 表」、E-0318 ④「Rarity 1→旗 0x10」（真字节＝rarity 1→0x20、其余→0x10）、E-0302 事实③⑩「选择入口不可达」外推到对局路径。
- 验收来源（预期值一律从摘要机械解析，不手抄）：evidence/summaries/e0332-unitanim-static.txt（S0–S8）、e0332-unitanim-corpus.txt（C1–C8；742 件 5131 条，MPQ 缺席时 skip）、e0332-unitanim-emu.txt（A–I：B2–B7／D 词表与分词、E1–E9 请求环与按索引体、F1／F2 选序 16 抽、G1–G13 时间推进、H1 18689 次采样与 H4 Footman 十六行位型、I1／I2 决策表）；探针 evidence/parsers/probe_e0332_unitanim_{static,corpus,emu}.py 可 --check 复跑。契约 9 先落：world_runtime/unit_attrs/appearance.rs 的 animation_rarity_flag（现 108 行）及其 trace／事件字段；对局实体路径旧入口 Skeleton::evaluate 改走契约 7。
- 范围与红线：仍阻塞分支不落（保持门按「开」建模、kind 8 事件面与两切换回调速度分量判据、首帧 delta 与显式时间槽写站时序、对局宿主矩阵与带基、深队列判据与两支未执行向量）——遇洞在任务记录登记（地址＋所需输入输出），不投 job、不猜值。复用不改义：glue/seqreq.rs（match_candidates／rarity_to_weight／filter_by_weight_flag／SpriteRng／SequenceQueue——菜单路径既有语义与套件必须逐位不变，只允许新增不改旧行为的接口）、render/anima/sampler.rs（evaluate_in_sequence）、render/anima_seqclock.rs 的 true_mod／wrap_core（菜单 SeqClock 行为不动；速率与 delta 四舍五入等对局差异按契约 5 另落）。菜单模型路径（ModelMesh::build_menu 与 render/model3d 的 Some(t) 支）零行为变化。anima_seqclock.rs 头注与勘误候选 10 相抵处只改注记。新逻辑落新子模块（建议 world_runtime/unit_anim/），超 1000 行文件不加逻辑。
- 先读代码（行数以当前文件为准）：world_runtime/unit_attrs/{appearance.rs,mod.rs,registry.rs}；script_runtime/unit_attrs_natives/q4.rs（SetUnitAnimation／ByIndex／WithRarity／AddUnitAnimationProperties，现 83–129 行）；render/entity_render.rs（头注 10–11 行；441 行旧入口）；render/model3d/animation.rs（230–233 行 None 支＝「旧承载（对局实体）」）；对局单位模型呈现现行走法先查 render/world_scene.rs、render/frame3d.rs、render/entity_model_source.rs、render/entity_binding.rs，定出最小改动面再动手；glue/seqreq.rs；render/anima_seqclock.rs。
- 文件面：上述产品文件＋新子模块＋必要的 mod 声明；测试落新文件（建议 tests/battle_unit_anim_e0332.rs）。不碰：script_runtime/trigger_host.rs、script_runtime/tick_exec.rs 及 tick_exec/、world_runtime/player_trig_geom/（BOOLEXPR-W）；render/atlas*、render/frameui/、font/、menuflow/、fdf/（M-TEXT-W）；render/terrain_*；render/anima/ 子模块、layer_anim.rs、geoset_anim.rs；glue/seqreq.rs 旧行为。既有生命周期文件（entity_store.rs、receive_damage.rs、world_events.rs）只允许最小调用点插入，请求方逻辑放新子模块。
- 撞面：与 BOOLEXPR-W 同在对局台账——台账只在收班时文末追加，追加前重读末节（现 R98），轮号按先落提交保号、后到让号；共享文档只动 EVIDENCE.md 的 E-0332 行（及落码时回写勘误候选处置所涉行的增补 token——他档正文不改）与 TRACKS.md TR-BATTLE「取证（battle R98…）」行的下一步句、前沿行对应句；提交前重取 HEAD、只改自己那句。
- 验证：先红后绿；定向套件＝新套件＋同域回归（grep 取全，至少含 battle_unit_attrs_e0318、menu_all_screens_seq_e0306、menu_timer_wallclock_e0270、anima_billboard_e0302、menu_layer_flipbook_e0303、menu_layer_alpha_e0303、menu_texanim_e0303、entity_render_e0235、entity_model_binding_e0229_e0235、world_scene_e0249／e0281／threemaps_e0282、native_coverage_audit_e0211、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt --edition 2021。被勘误推翻的旧锚（如 E-0318 ④ rarity 旗向量）逐处注明依据再改，不许改绿来路不明的锚。正式数（全量 --no-fail-fast 与 build）走隔离树（git archive 最新 main＋本窗文件叠加，testdata Junction，独立 target；删树前先 cmd /c rmdir 摘 Junction）；红集对 GATE-W 读数逐套件对账，既有红只应有一例（menu_panel_alpha_fix_e0307 part#13，重钉待用户裁决——照实留红）；出现其它红先在未叠加本窗文件的隔离树复跑定归属。基线：HEAD 4b94aef2 全量门尚无读数（GATE-V 在 70213a2f＝365 块 3923／1／0），以自己隔离树实跑为准。
- 账目：e0332.md 文末追加消费注记（契约 1–9 逐条落点、未接项＝仍阻塞分支、勘误候选处置表）；EVIDENCE.md E-0332 行开发列改「落码待验」；对局台账追加一节；TRACKS.md 两句；matrix.md 相应行状态格按实测改。收尾报告列：已落契约、未接项、新增审计行／结构化行、测试实跑数字。
```

### BOOLEXPR-W：对局线·写码（消费 E-0211 增补Z 落码契约 C1–C8）

```text
你是 BOOLEXPR-W 窗：纯消费写码，对局线——消费 docs/evidence/e0211.md 文末「增补Z」的落码契约 C1–C8：boolexpr 对象模型与叶求值、算子、折算环、聚合器、入口衔接（TriggerEvaluate／TriggerExecute／事件 fire）、枚举过滤、kind 来源；解除产品「条件在档＝结构化停」与四处非空 filter 拒面。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-boolexpr-consume-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。〔本机替代句同 UANIM-W〕

- 权威面：e0211.md 增补Z（约 687–1042 行）：Z1–Z9、落码契约 C1–C8（逐字照办）、验收向量表、仅运行期可得六条（他机只读探针配方，本窗不执行）、勘误候选表（归各归属窗；本窗只落其中「产品 trigger_host.rs 注释与 API」五条）、沿留①–⑧；e0239.md 文末「未决①–④闭合与勘误候选」；摘要 evidence/summaries/e0211-boolexpr-static.txt（§1–§11）与 e0211-boolexpr-emu.txt（§E0–§E10）；探针 evidence/parsers/probe_e0211_boolexpr_{static,emu}.py。上游只引不重取：增补M／P（M① 折算环与聚合器）、增补S（其「kind 驻留」「P④ 写方候选」已被勘误候选 1–3 改述）、E-0269 §2–§5、E-0245、E-0242。
- 验收来源：E1（And／Or／Not×{空,叶0,叶1}＋非 0/1 叶值 21＋6）、E2（两层嵌套 80）、E3（两基类 6）、E4（折算环 kind 0–7×九表 72）、E4b（建链 2 检）、E5（聚合器 64）、E6（CFilterFunc 12＋2 检）、E7（组枚举回调 16）、E8（setter 七步 7）、E9（Evaluate／Execute／fire 三体＋七 kind×七步）、E10（挂接链 8）——对拍面＝返回值、调用序、事件序、字段终态；预期值机械解析摘要。
- 范围与红线：C3 短路语义严格（And 左假不调右；Or 左真不调右；Not 子空→假）；C4 折算环跨条件全量求值、不得短路（条件函数的副作用必须全部发生）；C6 TriggerEvaluate 不增计数、TriggerExecute 不评条件、fire 门 kind==0 即返。C8：kind 实值＝运行期未取——沿用「零条件＝AND 折算＝真」建模锚，kind 输入面做成类型级单点、不做逐触发器 setter，不写探针配方以外的任何 kind 值。C2 内层码为空属原版未定义行为面——若按 0 处理须注记为有意偏差。沿留①–⑧只引用。过滤函数要同步执行 JASS 代码：先查在库重入协议（stream_vm::NativeBridge::take_reentrant_calls，TriggerExecute 动作同款）是否足以承载「压槽→调 VM→状态码==1 取出参原值」；不足则登记未决，不自造协议。
- 先读代码（行数以当前文件为准）：script_runtime/trigger_host.rs（现 503 行；29 行注记、333 行 TriggerEvaluate、394–421 行 aggregate 结构化停）；script_runtime/tick_exec/native/collections.rs（现 454 行；filter 站 37–55／127–143／198–216／369–373，Filter 创建 392–409）；script_runtime/tick_exec.rs 与 tick_exec/native.rs；world_runtime/player_trig_geom/trigger_event.rs（284 行 AddCondition 跟踪钩子）；script_runtime/player_trig_geom_natives/trigger_coroutine.rs；script_runtime/trigger_events.rs。
- 文件面：上述文件（tick_exec.rs 与 native.rs 仅必要接线）；新逻辑落新子模块（如 world_runtime/boolexpr/）；测试落新文件（建议 tests/battle_boolexpr_e0211.rs）。不碰：world_runtime/unit_attrs/*、script_runtime/unit_attrs_natives/*、render/*（UANIM-W 与 M-TEXT-W）、menuflow/、glue/seqreq.rs。
- 撞面：与 UANIM-W 同在对局台账（收班才追加、追加前重读末节、先落保号后到让号）；EVIDENCE.md 只动 E-0211 行（开发列／增补 token）与 E-0239 行开发列（现「未开发」→落码待验）；TRACKS.md 只动 TR-BATTLE 前沿行里「R97 取证班…写码窗待开」一句与待取证④对应句。
- 验证：先红后绿；定向套件＝新套件＋同域回归（jass_tick_exec_e0211_e0231、battle_state_e0211_e0231、battle_player_trig_geom_e0327、trigger_events_e0211、melee_stopmap_e0269、melee e2e 族、native_coverage_audit_e0211、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt --edition 2021。预期连带：native_coverage_audit 的 ArmedReject 台账与拒因直方图会变（「boolexpr vt+0x78 求值体未取」类拒面解除）——按实测改锁并在消费注记逐项列差；melee 停点表会出现新停点（条件可评后触发器前进）——照实重嵌或登记，不抹 Pending。正式数走隔离树，红集对 GATE-W 读数对账（规则同 UANIM-W）；基线同 UANIM-W。
- 账目：e0211.md 文末追加消费注记（C1–C8 逐条落点、ArmedReject 前后差、停点变化、未接项）；e0239.md 追加消费注记；EVIDENCE.md 两行；对局台账追加一节；TRACKS.md 两句；matrix.md 触发器行状态格。
```

### M-TEXT-W：菜单线·写码（下拉框标题／编辑框文字出字＋自适应文本真测扩屏）

```text
你是 M-TEXT-W 窗：纯消费写码，菜单线——三件同族文字面收尾：①Options 下拉框（PopupMenu）标题文字与编辑框（EditBox）文字产品未出字（产品缺面；E-0315 C4／C5 契约在库且 M15 已落码）；②自适应文本真测接线扩到其余带自适应文本帧的屏（LAN 子屏、地图列表等现 text_measurer=None 走估测）；③清「Options 文本测量器 'static 句柄持装配期定标（拉伸后估测按 1000）」沿留。零 REA job、零 War3.exe 启动（menu_preview 是自产程序，可运行）。任务记录=.zcode/plans/menu-text-emission-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。〔本机替代句同 UANIM-W〕

- 权威面：e0315.md 事实①（CTextFrame::sub[6/7] 自适应宽高）、事实④（CPopupMenu＋CMenu）、事实⑤（CEditBox）、契约 C1／C4／C5、消费注记一（M15 落点）、消费注记二（两条求值路径同源真测；其「沿留登记」＝本窗①②）；e0150.md／e0224.md／e0236.md 的字形格位与占比勘误段（第 105 轮）；e0294.md（字体链）；菜单台账第 101 轮（LAN 文本发射镜像接真实字形度量）与第 105 轮（OPTIONS-ALIGN-W 的根因、落码、未决）；任务记录 .zcode/plans/options-align-20261204.md（未决表⑥⑦）、menu-sp-cancel-resize-follow-20261204.md（'static 定标沿留）、lan-parity-consume-20261203.md。
- 方法：①先定因再改码——沿用第 105 轮读数工场的做法（离屏驱动＋确定性像素读数；工场脚本在其 .local/options-fix-20261204/，不在本机则按任务记录重写同类脚本）：对 Options 下拉框标题帧与编辑框帧逐站核对「帧树走查→文本解析（串键／TRIGSTR／占位）→字体选择→图集出字→quad 发射」断在哪一站；确定性读数定址后才落码，不凭观感。若断点在证据面（某控件类的出字规则未取证）→停下登记未决（地址＋所需输入输出），该件转取证窗，其余两件照做。
- 范围与红线：②只做「同族同源」——各屏 WidgetRenderOverlay.text_measurer 接 render::owned_text_extent_measurer 真测回调（与 Options 同一形：render::text_extent_of 无余量，余量 TEXT_WRAP_SLACK_PX 只进折行预算），不改各屏既有契约面；逐屏先取确定性读数（接线前后的布局矩形／墨心差）入任务记录，出现与原版转录相抵的位移只登记不调参。③按证据内办法解（随 resize_host 重建，或 measurer 内取当前 host 宽），不引入新的估测常数。不碰「选项页入场是否显示 tab 面板」（第 105 轮问题①已交用户核对，本窗不改默认）；e0307 part#13 钉值不动。
- 先读代码（行数以当前文件为准）：menuflow/assemble.rs（816–817 行接线处）、menuflow/options_widgets.rs（text_measurer 159／434／539 行）、menuflow/lan/{lmjoin_summary,mapinfo_pane}.rs（现直接调 default_text_extent_ui 估测）、其余各屏的 WidgetRenderOverlay 构造处（现 text_measurer 缺省 None；grep WidgetRenderOverlay／text_measurer: None／enable_adaptive_text 取全——第 105 轮沿留点名的是 LAN 子屏与地图列表，实际屏集以 grep 为准）；render/atlas.rs（TEXT_WRAP_SLACK_PX 96 行、text_extent_of 173 行、owned_text_extent_measurer 203 行）与 render/atlas/{emit,providers}.rs；render/frameui/{layout,widgets,text}.rs；font/metrics.rs。
- 文件面：上述文件；测试落新文件。不碰：world_runtime/、script_runtime/、render/entity_render.rs、render/model3d/、render/anima*（UANIM-W／BOOLEXPR-W）。menuflow/runtime.rs（3444 行）、menuflow.rs（2342 行）、menuflow/window.rs（1566 行）是超千行文件，只允许必要接线行，新增逻辑落子模块。
- 撞面：独占菜单台账（追加一节，轮号按收班时末节顺延；若 GATE-W 已代录则顺延其后）；EVIDENCE.md 只动 E-0315 行增补 token／开发列；TRACKS.md 只动 TR-GLUE／TR-FONT 前沿里对应一句。
- 验证：触及字体／图集／屏出字面——默认门之外另跑 fontraster 特性门（默认 war3rs.ps1 test 不含该门；形如 cargo test -p war3 --features fontraster）。定向套件：新回归＋font_cellplace_e0150＋menu_options_widgets_e0315＋font_chain_e0236／font_atlas_e0224／font_cjk_atlas_e0275＋menu_lan_subscreen_e0331＋menu_maplist_e0316／e0317＋evidence_index_format；cargo check 默认与 --features "render fontraster win32" 两配置；单文件 rustfmt --edition 2021；CRLF 文件（menuflow/runtime.rs 等）按既有行尾写并按字节核。收班出包（war3rs.ps1 package-milestone 双跑）＋离屏复跑确定性读数（下拉框标题／编辑框文字墨迹>0；各屏接线前后矩形差表），立即向用户报告包路径与读数。正式数走隔离树，红集对 GATE-W 读数对账（规则同 UANIM-W）。
- 账目：e0315.md 文末追加消费注记三；EVIDENCE.md E-0315 行；菜单台账一节；TRACKS.md 一句。
```

### GATE-W：验证与文档账目窗（HEAD 全量门读数＋桥级台账＋冷文档对齐）

```text
你是 GATE-W 窗：验证与文档账目窗（GATE-V 同款：零 crates/ 改动、零取证、零 REA job、零新 E-ID、零 War3.exe 启动）。三件：(a) 当前 HEAD 完整全量门读数；(b) 桥级台账读数；(c) 冷文档状态句对齐与账目补录。任务记录=.zcode/plans/gate-w-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。〔本机替代句同 UANIM-W〕

- 前件与方法照抄 .zcode/plans/gate-v-20261204.md：隔离树（git -c core.autocrlf=false archive <HEAD> | tar -x，放 .local/gate-w-<日期>/iso；testdata 指向主目录语料的 Junction，建后核 War3.exe／Game.dll 两枚 sha256；独立 CARGO_TARGET_DIR；删树前先 cmd /c rmdir 摘 Junction）；长跑输出重定向落盘、退出码另写 .exit（不接管道）；读数由脚本从日志机械解析（块＝test result: 行，通过／失败＝各行求和）；GATE-V 的 parse_gate.py 不在本机则重写。
- (a) 基点＝开工时 fetch 后的 origin/main（写这份任务书时＝4b94aef2）。跑 ./war3rs.ps1 build 与 cargo test --workspace --no-fail-fast。对账两步：①对 GATE-V 读数（隔离树 70213a2f＝365 块 3923 passed／1 failed／0 ignored、build EXIT=0）逐套件比对，计数差逐条归因到基点后的五笔代码提交——3b2e1d48（atlas 可见性修复）、094dd23c（FMOD-W：新套件 battle_fmod_e0330 9 例、battle_ai_drive_e0330 +1）、b8ee034b（SP 返回链＋拉伸：menuflow lib +2）、2b321d66（世界相位窗口适配器）、4b7ef8a9（背景相机 aspect）——归因法同 GATE-V（逐提交 #[test] 净数）；②红集：既有红＝menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand（part#13；第 103 轮已定因，重钉待用户裁决）——照实留红、不重钉、不删不改白名单；新红逐条归因到提交，只登记不修。
- (b) cargo test --workspace --test native_coverage_audit_e0211 -- --nocapture --test-threads=1：从实际输出抄桥级台账（全表与 common.j 的 ArmedOk／ArmedReject／TableUnsupported、族级分项、拒因直方图），与 GATE-V (b) 节读数逐项比对（基点应仍为全表 1157／134／0、common.j 1108／52／0；不同则如实列出并归因）。
- (c) 冷文档：只改状态句、逐句注明来源。至少四处：①docs/TRACKS.md「台账末节索引」菜单行末节「第 66–96 轮」与对局行末节「R92」→按台账实况改述（菜单台账现末节第 105 轮，其后 Play 断点刀与两缺陷刀尚无台账节；对局台账现末节 R98）；②TRACKS 总览 TR-RENDER 行「①层表装载写方+②+0x78 沿留」与世界渲染台账 w44⑤／⑪ 的闭合记载相抵——以详情档与台账为准核对后改述；③TR-BATTLE 总览行「文件面外牵连 PlaceRandomUnit 阈值折回撤除待裁决」疑已过时（script_runtime/unit_attrs_natives/q5_q6.rs 745–747 行现为「不再折回」）——核对提交归属后改述；④README／docs/ARCHITECTURE.md／matrix.md 的桥级台账读数与「下一刀」句按 (a)(b) 实测同步；⑤docs/EVIDENCE.md「可用来源与状态」段与 docs/PROJECT.md 状态段写「菜单像素面以用户 2026-11-27 目测第 58 轮包『还是有差距』为准」，而 TRACKS TR-HARNESS 行记「用户 2026-11-28 目测该包回执『现在很好了』」——两句相抵：按菜单台账第 58／65 节原文并列两条回执的对象（屏与包）与日期后改述，不折算完成度，「没有任何功能面通过原版一致性验收」结论句一字不动；核对日期句同步。可选账目补录：菜单台账文末代录缺失的两节——单人 Play 生产断点刀（6202978b；任务记录 menu-play-seam-20261204.md）与 SP 返回链＋窗口拉伸＋追加缺陷③④（b8ee034b／2b321d66／4b7ef8a9；menu-sp-cancel-resize-follow-20261204.md）——逐句取自两份任务记录与提交说明，节首标「代录（GATE-W）」，不补造读数；收班时菜单台账若已有他窗在途或新落节（M-TEXT-W），只补仍缺的节并按末节顺延。
- 撞面：零 crates/ 触碰、隔离树验证——与三个写码窗零撞面；共享文档只动上述几句，提交前重取 HEAD、只改自己那句（他窗在途增量不卷入）；不占台账轮号（代录节除外）。跨机注记：GATE-V 读数出自另一台机器（cargo 1.100.0）；本机工具链（rustc 1.99.1 stable）与适配器以实跑为准，像素计数类钉值随适配器 ±1（第 103 轮）；任务记录只写工具链版本与适配器名这类操作事实。
- 验证：改了 docs/EVIDENCE.md 就在叠加本窗文档的隔离树跑 cargo test --workspace --test evidence_index_format 须绿；任务记录如实写读数出处（日志路径）与归因表。
- 产出：任务记录（读数表、逐套件对账、归因表、桥级台账、文档改动清单与来源）；收尾报告给用户三件：HEAD 全量门是否仍只有一红、新红归属、写码窗可引用的基线数字。
```

### HUD-EV（可加开，第五窗）：对局线·取证（对局 HUD 深层）

本机前置：先装 `unicorn==2.1.4` 到 `<仓库>/.local/pylib` 并过 `python -I evidence/parsers/uc_emu32.py --selftest`；装不上则本窗放另一台机器。与 UANIM-W／BOOLEXPR-W 共用对局台账，建议错峰收班。

```text
你是 HUD-EV 窗：纯取证，对局线——对局 HUD 深层取证班（用户进入对局后直接看到的面；现多处「已落码待验」但有证据洞）：Q1 资源栏（黄金／木材／人口／食物）setter 体与累加域——E-0209 未决沿留①（docs/evidence/e0209.md 433 行：setter 体 6f38d250／6f38d400、FUN_6f039860 上界、DAT_6fbe{6574,6578} 累加域未取证，产品只记实参不回写累加）；Q2 小地图绘制体与点击／拖拽换算（无专档）；Q3 肖像／单位信息帧取图与刷新；Q4 血条渲染发射体——E-0264 未决①（docs/evidence/e0264.md 96–98 行「血条渲染发射体仍=未决①」）与 E-0314 已落的「生命值／法力／血条」族 4 名 native 的呈现侧衔接。零 crates/ 行为码（语料测试可加，MPQ 缺席时 skip）、零 War3.exe 启动／attach、零 REA job（零桥 capstone＋uc_emu32）。任务记录=.zcode/plans/battle-hud-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。〔本机替代句同 UANIM-W〕

- 查库先行：docs/evidence/ 全文与 evidence/summaries/ 按小写屏名／帧名 grep（minimap／portrait／resource／gold／lumber／food／upkeep／healthbar）——E-0209（39 类帧族与注记四~八）、E-0255（背板四态／结果码域／资源→HUD 文本链，消费注记一二）、E-0223、E-0314 T 系列（血条四函数）、E-0245（资源／人口／科技四族容器格 state+0x80+i*0x10）、E-0264、E-0311 Q6（多面板与 HUD 状态机）；命中即引不重取。
- 要答（每问给「可落码分支／仍阻塞分支」＋落码契约＋验收向量）：Q1 资源值从容器格到 HUD 文本帧的写方全集与格式化、累加动画（若有）、与四态背板的联动；Q2 小地图绘制体（地形／单位点／视野遮罩／相机框）调用序、世界↔小地图像素换算、点击与拖拽换算；Q3 肖像的模型／图标取图链与选中变化刷新；Q4 血条发射体（quad 尺寸／颜色分段／显隐门／缩放）及其与 E-0314 已落 4 名 native 的衔接点。
- 红线：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道（字节级调用站扫描＋执行台）并留脚本；运行期读数只写配方不执行；不解释读数、不做视觉判读、不调参数。新面新登 E-ID：登记前 git show HEAD:docs/EVIDENCE.md 核末号（现 E-0332）并确认 docs/evidence/ 无同号未跟踪件，撞号按先认领先提交保号、后到让号；既有面的收窄追加到原条目详情档文末。索引行字数纪律见 EVIDENCE「登记格式」。
- 产出：详情档（新 E-ID，或 e0209／e0264 的增补节）＋EVIDENCE.md 索引行（跑 evidence_index_format 须绿）＋探针入 evidence/parsers/、摘要入 evidence/summaries/（--write 双跑同哈希、--check 逐字节一致）＋TRACKS.md TR-BATTLE 挂号一句＋对局台账一节（收班时追加，追加前重读末节，先落保号后到让号）。
- 撞面：零 crates/；与 UANIM-W／BOOLEXPR-W 共用对局台账与 TRACKS TR-BATTLE 节，建议错峰收班；E-0264.md 里 E-0332 的勘误候选句不改（归 UANIM-W 消费注记处置）。验证只跑 evidence_index_format，任务记录如实写聚焦口径。
```

## 候选池（不同时铺开，按需取用）

对局线取证（均为零桥，须先装 unicorn）：
- E-0332 静态可达未决 EV2：未决②精灵旗标 0x4000000 写方与 animProps 装载来源、⑤未执行向量四项（深队列判据／旗 bit12 支／按索引体排队路／CAnim 旗 0x10 保存恢复两体）、⑧非单位归属站请求语义（e0332.md「未决」节）——建议 UANIM-W 收班后开，避免同改 e0332.md。
- E-0211 增补Z 沿留 EV2：②q 缓存粒度（FUN_6f03a760／6f03a780）、③FUN_6f1bfac0 状态码语义、⑤FUN_6f266f90 内部、⑥CTriggerWar3 槽 8 转调体、⑦TriggerClearConditions／TriggerRemoveCondition 体、⑧内建触发器挂接链——建议 BOOLEXPR-W 收班后开。
- 单位呈现深层：E-0264 未决①–⑩（血条／GEOA 顶点色／TeamColor 索引站／叠层贴印几何）——可与 HUD-EV 合班。
- 输入链：E-0262 未决 1–7（CCommandBar vt 基与命令卡点击→能力→订单 id 换算体、框选拖拽写入链 FUN_6f3681c0／FUN_6f379120、UI 点单带挂接面、选集容器类名终裁）；对局内热键面（证据索引无专行，从零取证）。
- 录像：E-0214 未决①（0x10／0x22 记录体 schema，真档回放全流走查前置）。胜负判定深层：胜负赋值≥3 直接写点与布尔格接行为（matrix 对局节）。E-0254 相机未决①..⑥。粒子物理／绘制（E-0313 未决 U-1..U-3）。R96 移交五条（NaN／Inf 输入域、中间段重排 deadline 形、FUN_6f052f30 三份同体归并、motion_walk_step 的 |hdg|≥2π 归一化改消费 soft_fmod、补货 native 接 AgentTimer::arm）与 U-AIC2–U-AIC4。

对局线写码：
- R87 派刀③：`GetPlayerController` 读序缺省（tick_exec/native/players.rs 248 行、tick_exec/records.rs 530 行）——待用户裁决后开。

菜单线：
- 装载屏逐帧耦合：先取证后写码。证据面＝E-0271 未决③④（会话挂接三体细面、FUN_6f2ed9d0 余量消费侧与 FUN_6f154da0 时间源）＋E-0238「帧节拍来源」沿留＋E-0212 装载链的切片面；产品现状＝bin/game_client/main.rs 501–503 行同步 `LoadSession::run()`，装载屏只在菜单相位一闪（任务记录 menu-play-seam-20261204.md 未决 1；e0286.md 已记「U-NAV-4 建模材料齐」）。
- LanIngameEvent 总装写码窗：接 netcmd 命令泵与对局世界（屏 11 Start→world_runtime；菜单台账第 99 轮未决，C12 落码时 runtime.rs 零改动）。E-0287 消费（21／22／23 三屏 slot55 对表，索引「未开发（处置改判解锁）」）。E-0273 余 C 类屏。
- 取证：E-0331 未决①③（LAN 游戏行文本装配、`[pane+0x194]` 位写方）；Campaign `[+0x3d4]` 3D 场景精灵本体（触发链在 e0306.md）；CJK 字形步进差（第 101 轮：13 对 9.4px/字）；e0224 新未决 i／j／k 与非 FIXEDSIZE 整格缩放；E-0161 六项（低优）；E-0217／E-0294 未决。
- 菜单线六文件拆分（纯重构，方法照 split-modules-20261204.md）：menuflow/runtime.rs 3444、lan_net.rs 2549、menuflow.rs 2342、window.rs 1566、assemble.rs 1481、lan.rs 1421 行——与任何菜单写码窗互斥，M-TEXT-W 收班后可开。

世界渲染／资产：
- J6 运行期像素对拍（须运行原版，按 AGENTS 口径须用户批准）；桥热后补待桥 43 体；E-0305 未决①–④；E-0298 未决④（wpm 显示生效时序与 bit2 附加层生产方）；E-0212 残项④；E-0234 勘误候选回写（待核清单 7）；E-0152 边角；E-0326 未决② 运行时挂载（menuflow 域）；render/terrain_geoset.rs 41 行过期注释。

运行期只读探针（须用户明示批准，窗口模式＋离屏）：
- E-0211 增补Z 六条（kind 实值／共享粒度／域对象 q／AGILE 节点／Ipse 指针／VM 状态码）；E-0332 未决④（首帧 delta／显式时间槽写站时序／RNG 状态）；运动线最小 2 项（查询对象 B 真图距离场态＋主路径器 WPM／足迹叠写与 `[Agile+0x80]`／`[0x6fb593cc]` 现值）；E-0160 战役列表运行期值；E-0234⑧ 菜单块 d0 实样。

工程债：
- ITEM2 域四文件与 render/particle2.rs 拆分（item_natives.rs 1594、item/shop.rs 1493、item/inventory.rs 1067、particle2.rs 1709）——item_natives.rs 可能与 BOOLEXPR-W 的物品枚举 filter 站相交，该窗收班后再开。

## 总验收

- 写码窗（UANIM-W／BOOLEXPR-W／M-TEXT-W）交实际 API、证据向量、行为边界与真实 test／build 输出；正式数出自隔离树并注明基准；既有向量没有被改绿，被证据推翻的旧锚逐处注明依据；仍阻塞分支与未决项如实登记，Pending 没被抹掉。
- 验证窗（GATE-W）交 HEAD 全量门读数、逐套件对账与归因表、桥级台账、文档改动清单；既有红照实留、不重钉。
- 取证窗（HUD-EV）交「可落码分支＋仍阻塞分支」，每条结论带地址或实值出处；新探针与摘要双跑同哈希。
- 总控核对：共享文档没有回退他窗的行、台账没有重号、`evidence_index_format` 绿；三本台账末节与 TRACKS「台账末节索引」一致。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
