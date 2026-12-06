# 后续并行开发提示词（2026-12-05 第十一批——第十批开窗后的修订版；已被第十二批接续）

> **开窗请用第十二批 `parallel-development-prompts-20261205c.md`，不要再从本档复制任务书。**（2026-12-05 20:30 核）本档五窗现状：UANIM-W、BOOLEXPR-2、DOCS-W、HUD-EV 已按本档收班（`ca20d90d`／`8fc54a9c`／`9eb3d13c`／`94438d9a`）；M-TEXT-EV 在途收班登记中（E-0334 未入库）。用户新令「最多同时6个窗口进行开发」——在途窗计入，补位按第十二批「候选池」序。本档其余内容保留作第十一批的记录与候选池。

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `E:\MigratedData\WorkCode\CodeGame\war3rs`。

**本批所有窗口的验证口径＝2026-12-05 12:15 用户令「多窗口开发不要全量跑」（AGENTS.md／CLAUDE.md 同条，提交 `07ec75a9`）：只跑定向套件（本刀新套件＋同域回归）与触及面 `cargo check`；`./war3rs.ps1 test`／`build`、`cargo test --workspace` 一律不跑，隔离树上同样不跑；任务记录写定向套件实际输出并注明「全量未跑（多窗口令）」。开工与收班前先 `git log -3 --oneline` 并重读 AGENTS.md 用户令段——令会在会话中途入库。**

**快照（2026-12-05 13:58 核）：本机 main＝`d09058b6`，领先 origin/main（`4b94aef2`）4 笔未推送（`07ec75a9` 令文／`02ddab12` M-TEXT-W／`f6e41eac` BOOLEXPR-W／`d09058b6` 菜单台账补记）；工作树净（两份派工档未入库）。第十批五窗状态：M-TEXT-W 已收班（`02ddab12`，菜单台账第 106 轮，新套件 `menu_text_emission_e0315` 8/8、同域定向零红；新包 `dist/menu-preview/menu_preview.exe` sha256 `968ca8ee…`）；BOOLEXPR-W 已收班（`f6e41eac`，对局台账 R99，`battle_boolexpr_e0211` 21/21、同域 20 个二进制 210/210；未接 U1–U5）；UANIM-W 13:50 已开工在途（读证据阶段，工场 `.local/uanim-w-20261205/`）；GATE-W 作废（全量门被令禁）；HUD-EV 未开（本批重发）。三本台账末节：菜单第 106 轮／对局 R99／世界渲染 w44⑱。全量门最近读数仍是 GATE-V 隔离树 `70213a2f`＝365 块 3923 passed／1 failed／0 ignored，其后七笔代码提交（`3b2e1d48`／`094dd23c`／`b8ee034b`／`2b321d66`／`4b7ef8a9`／`02ddab12`／`f6e41eac`）都只做过定向验证——多窗期不补，欠账见「派工前须知」3。**

前件＝`parallel-development-prompts-20261205.md`（第十批；候选池沿用，本批只列增删）。**每窗先读 `.zcode/plans/dispatch-template.md`「窗口公共段」并照做**；该档「验证」段的全量门口径在多窗期按上面的用户令不执行。下面每窗只写增量。

## 给在途 UANIM-W 窗的补充句（贴进那个窗口；它拿到的任务书早于新令）

```text
补充（用户令 2026-12-05 12:15「多窗口开发不要全量跑」，AGENTS.md／CLAUDE.md 已入库 07ec75a9）：本窗任务书「验证」段里「正式数（全量 --no-fail-fast 与 build）走隔离树」「红集对 GATE-W 读数逐套件对账」「基线：HEAD 全量门…以自己隔离树实跑为准」三句作废——不跑 ./war3rs.ps1 test／build，不跑 cargo test --workspace（隔离树上同样不跑）；只跑本刀新套件＋同域定向回归（可在隔离树、独立 target）与触及面 cargo check。GATE-W 没有读数，不做对账。任务记录「验证结果」写定向套件实际输出并注明「全量未跑（多窗口令）」。另：对局台账末节已是 R99（BOOLEXPR-W，f6e41eac），追加前重读末节、轮号顺延；停点表以当前 HEAD 为基线（R99 已核过对 4b94aef2 零变化），只设 STOPMAP_OUT、勿设 STOPMAP_FRAMES。任务书回归清单里「world_scene_e0249／e0281／threemaps_e0282」的全名是 world_scene_e0249、world_scene_e0281、world_scene_threemaps_e0282。
```

## 派工前须知（本节不贴给窗口）

1. **两份派工档都未入库**（第十批、第十一批）。按 `3b38219c`／`dfc5bccd` 先例自行提交，或随首个收班窗入库。
2. **模板记忆文件在本机不存在**：`dispatch-template.md`「开工 1」要求读记忆 `war3rs-window-common-prompt`，其路径在 `war3rs-c77917f49ec1234c` 记忆目录；本机目录是 `war3rs-bee2c3fd190aabcd`。今天两窗都是靠任务书里的「本机替代句」正常开工收班的——照本批开窗即可，不必再处理。
3. **全量门欠账**（多窗期不跑，等多窗期结束后单补一次）：最近读数的基点 `70213a2f` 之后已有七笔代码提交只做过定向验证，其中 `b8ee034b` 动了 `menuflow/` 下 11 个源文件，`02ddab12`／`f6e41eac` 分别动了 14／15 个源文件。届时一并补：菜单台账代录两节（单人 Play 断点刀 `6202978b`；SP 返回链＋拉伸＋缺陷③④）、桥级台账复核（R99 已有一次零差读数：全表 1291＝ArmedOk 1157／ArmedReject 134，`common.j` 面 1160＝1108／52）。
4. **取证环境已就绪**：unicorn 2.1.4 已装在 `<仓库>/.local/pylib`，`python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest` 10/10 PASS（2026-12-05 13:55）。
5. **4 笔提交未推送**：换到另一台机器开发前先推送，否则那边看不到今天的令文与两刀。
6. **需要你回执或裁决的**（都不挡开窗；相关窗照「留红不重钉／不改默认／不选边」处理）：
   - M-TEXT-W 新包 `dist/menu-preview/menu_preview.exe`（sha256 `968ca8ee…`，源 `02ddab12`）——TRACKS TR-FONT 前沿写的下一刀就是你对这个包的目测回执。
   - 多窗期菜单写码窗收班是否仍出包：`war3rs.ps1 package-milestone` 不在禁令字面内，但属构建步骤；本批四窗都不出包，留给菜单后续写码窗时再定。
   - e0307 part#13 重钉值与逐像素计数钉的跨适配器口径（菜单台账第 103 轮）。
   - 选项页入场是否显示 tab 面板（第 105 轮问题①：证据链定谳原版入场即无面板，产品不改默认，请在原版核对）。
   - `GetPlayerController` 读序缺省（R87 派刀③）——裁完才开对应写码刀。
   - 运行期只读探针是否在本机执行（kind 实值六条／E-0332 未决④／运动线最小 2 项等）：口径见 AGENTS.md 2026-11-13 15:58 令，每次执行须你明示批准。
   - 首帧 dump 非确定与取帧口径（TR-HARNESS 三项，沿旧未裁）。
7. **环境提示**（今天两窗实录）：
   - 你自己运行的 war3.exe（经 siyou_client.exe 启动的 1.26）会占 `127.0.0.1:6112`，此时 `lan_net` 回环测试必红——是环境红不是回归；窗口按「netstat 查占用、不改测试、不杀进程」处理。
   - 本机跑自产 menu_preview 的窗口必须用加固版离屏驱动（巡视本进程全部顶层窗口、客户域 ≥400×300 判主窗、在屏超 0.5 s 杀进程）：今天 M-TEXT-W 窗两次违令（主窗口在屏 15–20 秒、闪现 0.1–0.2 秒）都出在选窗失误上。样本 `.local/menu-text-20261205/drive_text.py`，配方在本机记忆 `menu-preview-offscreen-driver-recipe.md`。本批四窗都不跑预览。
8. **并行约束（为什么这样分）**：BOOLEXPR-2（写码）与在途的 UANIM-W（写码）文件面零交集——前者在 `script_runtime` 的触发器／VM／枚举站与 `world_runtime/boolexpr`，后者在 `world_runtime/unit_attrs`＋`unit_anim`＋`render`；两窗同在 `script_runtime/unit_attrs_natives/` 目录下改不同文件（`q5_q6.rs` 对 `q4.rs`），目录声明文件 `mod.rs` 都不动。M-TEXT-EV、HUD-EV、DOCS-W 零 `crates/` 触碰。对局台账同时挂 UANIM-W、BOOLEXPR-2、HUD-EV 三窗——只在收班时文末追加，追加前重读末节，先落提交保号、后到让号；共享文档 blob 在提交同一 Bash 序列里从当前 HEAD 重建（R99 配方）。定向套件建议在隔离树跑（`git archive HEAD`＋本窗文件叠加，独立 target）——只为不占主目录构建锁、不被他窗半成品干扰，隔离树上同样不跑全量。

## 第十一批（现行；四窗可同时开，与在途 UANIM-W 并行）

### BOOLEXPR-2：对局线·写码（R99 未接项——U5 十站扩面＋U1／U4 native 臂内嵌套 VM 通道）

```text
你是 BOOLEXPR-2 窗：纯消费写码，对局线——承接 R99（提交 f6e41eac）登记的未接项。A 段＝U5：其余带 filter 的枚举 native 十站按 E-0211 增补Z C7 改写（现「非空即拒」→空过滤式全过、含叶结构化拒）；B 段＝U1／U4：native 臂内同步嵌套 VM 调用通道（JASS 调 TriggerEvaluate 带叶条件、枚举站含叶过滤式、native 臂内 fire 两站；TriggerExecute 动作的槽 2 窗口），方案先行再落码。U2（Condition(null)／Filter(null)）与 U3（条件表执行期增删）不动——前者是证据洞，后者是原版未定义面。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-boolexpr2-consume-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；其中「验证」段要求跑 ./war3rs.ps1 test／build 与 cargo test --workspace 全量门的句子，按 2026-12-05 12:15 用户令（AGENTS.md／CLAUDE.md「多窗口开发不要全量跑」，提交 07ec75a9）不执行——多窗期只跑定向套件（本刀新套件＋同域回归）与触及面 cargo check，任务记录写定向套件实际输出并注明「全量未跑（多窗口令）」；开工与收班前先 git log -3 --oneline 并重读 AGENTS.md 用户令段（令会在会话中途入库）。本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。本机替代：公共段「开工 1」所指记忆文件 war3rs-window-common-prompt 在本机不存在——不要为此停工，也不要凭印象补纪律；公共纪律以 AGENTS.md、docs/COLLABORATION.md、evidence/README.md、docs/EVIDENCE.md「登记格式」为准并照做，另读本机记忆目录 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-bee2c3fd190aabcd\memory\ 下的 parallel-window-coordination-gotchas.md、shared-doc-blob-eol-window-stage-trap.md、war3rs-window-m-test-race-traps.md、python-heredoc-edit-gotchas.md、reread-agents-orders-land-mid-session.md、boolexpr-w-r99-knife.md。仓库根＝E:\MigratedData\WorkCode\CodeGame\war3rs；构建环境以本机实跑为准。

- 权威面：docs/evidence/e0211.md 文末「增补Z」与「消费注记Z」（约 687–1086 行：Z6 空过滤式语义、C2／C3 叶求值与短路、C6 入口、C7 枚举过滤与槽号、验收向量表、未接项 U1–U5）；任务记录 .zcode/plans/battle-boolexpr-consume-20261205.md「重入协议判定」节（四条在库通道的逐条判定——B 段的起点，已判部分不重查）与其「未决与未接项」节；摘要 evidence/summaries/e0211-boolexpr-static.txt、e0211-boolexpr-emu.txt。证据侧对应体：叶调码 FUN_6f1da9a0→FUN_6f1bfac0（先清出参→0x6f7e2fa0→EAX 状态码）；锚 FN_FILTER_EVAL 0x6f1e04c0。沿留①–⑧只引用不取值。
- A 段（先做，可单独成刀先提交）十站现址（行数以当前文件为准）：script_runtime/misc_ui_flow_natives/select.rs:68（GroupEnumUnitsSelected；72 行 filter!=0 即拒）；misc_ui_flow_natives/world_aux.rs:291（ForceEnumAllies／Enemies，force_enum 助手；288–290 行注释写明「非空即结构化拒」）；unit_attrs_natives/q5_q6.rs:354（GroupEnumUnitsInRangeCounted）／392（InRect）／425（InRectCounted）／456（OfType｜OfTypeCounted）；item_natives.rs:1570（EnumItemsInRect）；doodad_audio_natives.rs:417（EnumDestructablesInRect）。改法照 script_runtime/tick_exec/native/collections.rs 四站（R99 已落）：空过滤式→照常枚举全过；含叶→结构化拒，拒因用 trigger_host.rs 的 LEAF_NEEDS_VM（A 段时）。B 段落通后，这十站与 collections.rs 四站、trigger_host.rs:617 的 TriggerEvaluate 一并解除该拒因。各站外壳语义（句柄解析失败早退、清掩码顺序、零副作用）以各自在档证据为准，不因接 filter 改外壳。
- B 段（方案先行）：问题＝桥是 VM 的被调方，native 臂内拿不到「同步跑一个进入字并取回 {状态码, 出参原值}」的能力。在库现状：script_runtime/stream_vm.rs:360–379（NativeBridge trait 的 take_reentrant_calls／next_spawned_thread／record_spawned_exit 默认实现）与取用站 stream_vm.rs:1343／1375／1408（都在 native 返回之后）；script_runtime/tick_exec/native.rs:274／304／327（桥实现）；script_runtime/tick_exec/runtime.rs:169（注记「native 臂内不可重入第二个 VM」）／:359 run_entry／:441 run_core_entry（域层同步跑进入字，VM 外路径已在用）。先读这些再定方案。方案写进任务记录「B 段方案」节：通道形状（例如 native 臂挂起→VM 主环跑进入字→带 {code, return_value} 恢复，或别的在库可承载形）、对既有三通道的影响、journal 步、被否方案与理由；然后实现。可观察语义只以增补Z 为准（同步、状态码==1 取出参原值、短路序、TriggerEvaluate 不增计数）；通道的工程形状由你定，但 VM 外路径的既有行为不得变。若读完判定无在库可承载形且须改 VM 指令语义——停下，登记未决，不硬做。
- 红线：不写任何 kind 实值或沿留①–⑧取值；U2／U3 保持现状；native 臂内路径落通前保持结构化拒（不留半接状态）；stream_vm.rs 是 VM 核——改动限定在通道所需最小面，VM 指令语义零变化（现有 VM 套件逐位不变）。
- 文件面：A 段五文件＋必要测试；B 段 stream_vm.rs、tick_exec.rs、tick_exec/{native,runtime,boolexpr_eval,journal,events}.rs、trigger_host.rs、trigger_events/、world_runtime/boolexpr/、tick_exec/native/players.rs（RemovePlayer）与 variable_events.rs（写监视）两处 fire 站；测试优先扩 tests/battle_boolexpr_e0211/（vec／domain／jass／product 四件）。不碰：world_runtime/unit_attrs/、script_runtime/unit_attrs_natives/q4.rs、render/（UANIM-W 在途）；menuflow/、render/atlas*、render/frameui/、font/；jass/native_table.rs 的签名表。UANIM-W 窗同时在改 script_runtime/unit_attrs_natives/q4.rs——本窗只动同目录的 q5_q6.rs，目录声明文件 mod.rs 两窗都不动（确需改动先在任务记录披露）。item_natives.rs 只动 EnumItemsInRect 一站（该文件超千行，不夹带重构）。
- 撞面：对局台账现有 UANIM-W 在途（末节 R99；HUD-EV 若开也在此）——台账只在收班时文末追加，追加前重读末节，轮号按先落提交保号、后到让号；共享文档 blob 在提交同一 Bash 序列里从当前 HEAD 重建并给 window_stage.py commit --base <该 HEAD>（R99 配方）。EVIDENCE.md 只动 E-0211 行；TRACKS.md 只动 TR-BATTLE 前沿行里 R99 未接项对应句。
- 验证（定向口径，全量未跑）：A、B 两段各自先红后绿。同域回归取 R99 的 20 个二进制（battle_boolexpr_e0211、jass_tick_exec_e0211_e0231、battle_state_e0211_e0231、battle_player_trig_geom_e0327、trigger_events_e0211、trigger_journal_e0211_e0231、jass_trigger_e0211、melee_stopmap_e0269、melee_armed_e0269、melee_e0278、melee_parity_e2e_b8、melee_closure_audit_e0269、world_entry_script_e0231、jass_enum_rng_e0269、death_source_e0263、variable_events_e0242、battle_item_e0309、battle_misc_ui_flow_e0328_bridge、evidence_index_format、native_coverage_audit_e0211）＋VM 核套件（grep stream_vm／jass_vm 取全）＋触及文件所属域套件（item／doodad_audio／misc_ui_flow／unit_attrs，grep 取全）；cargo check --workspace --all-targets；单文件 rustfmt --edition 2021。native_coverage_audit 前后各跑一次（--test-threads=1 落盘）比两表，差值逐项写进消费注记（A 段预期 ArmedReject 台账与拒因直方图会变）。停点表：只设 STOPMAP_OUT，勿设 STOPMAP_FRAMES；以开工时 HEAD 在纯 HEAD 隔离树取基线，再比本窗差（他窗先落导致基线变化时先重取基线）。定向套件可在隔离树跑（git archive HEAD＋本窗文件，独立 target）——隔离树上同样不跑全量。
- 账目：e0211.md 文末追加消费注记（A／B 两段逐项落点、U1／U4／U5 处置、审计前后差、停点变化）；EVIDENCE.md E-0211 行；对局台账一节；TRACKS.md 一句；matrix.md 相应行。收尾报告列：已接通路径、仍拒路径、审计差、定向套件实跑数字、全量未跑。
```

### M-TEXT-EV：菜单线·取证（文字面证据洞——编辑框／展开菜单项／字体父链／逐字符步进）

```text
你是 M-TEXT-EV 窗：纯取证，菜单线——闭 M-TEXT-W（菜单台账第 106 轮，提交 02ddab12）转出的文字面证据洞，交一份写码窗可直接消费的契约。任务记录里的「未决项」表在 .zcode/plans/menu-text-emission-20261205.md 文末，五问对应其编号：Q1 编辑框文字帧 CEditBox+0x254 的 ctor 侧字体／对齐／色与容器锚（未决①③）；Q2 展开菜单项 CMenu 逐项文字帧（未决②）；Q3 字体父链 FUN_6f0999d0 递归到屏缺省档的全句＋CTextButtonFrame ctor 内帧哨兵位（未决⑤，连带未决⑦战役下拉标题）；Q4 fit_game_creator_text 逐码点步进内环 0x6f0db5c0（未决⑥）；Q5 标题帧 JustV=1 增补登记（未决④，只登记不扩证）。零 crates/ 行为码（语料测试可加，MPQ 缺席时 skip）、零 War3.exe 启动／attach、不跑 menu_preview。任务记录=.zcode/plans/menu-text-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；其中「验证」段要求跑全量门的句子，按 2026-12-05 12:15 用户令（AGENTS.md／CLAUDE.md「多窗口开发不要全量跑」，提交 07ec75a9）不执行——本窗零 crates/ 触碰，只跑 evidence_index_format；开工与收班前先 git log -3 --oneline 并重读 AGENTS.md 用户令段（令会在会话中途入库）。本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。本机替代：公共段「开工 1」所指记忆文件 war3rs-window-common-prompt 在本机不存在——不要为此停工，也不要凭印象补纪律；公共纪律以 AGENTS.md、docs/COLLABORATION.md、evidence/README.md、docs/EVIDENCE.md「登记格式」为准并照做，另读本机记忆目录 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-bee2c3fd190aabcd\memory\ 下的 parallel-window-coordination-gotchas.md、shared-doc-blob-eol-window-stage-trap.md、python-heredoc-edit-gotchas.md、reread-agents-orders-land-mid-session.md。仓库根＝E:\MigratedData\WorkCode\CodeGame\war3rs；构建环境以本机实跑为准。

- 查库先行（命中即引不重取）：6f0ae290 在 e0108.md（未决③）／e0188／e0215／e0225 与 10 份摘要；6f0b2010 在 e0108／e0188／e0225；6f0999d0 在 e0165／e0224／e0294／e0315（E-0275②／E-0224②／E-0236 父链与逐控件选择链）；6f0db5c0 在 e0111／e0224／e0217／e0234；6f2a2540 在 e0255／e0294／e0331（Q11）；6f17fb90 在 e0315／e0331；6f0b38c0 在 e0315（消费注记三）。逐处读清「已载到哪一步」，只补缺的那段。
- 取证通道：零桥优先（capstone＋evidence/parsers/uc_emu32.py 真字节对拍；本机 unicorn 2.1.4 已装在 <仓库>/.local/pylib，开工先过 --selftest）；确需反编译体／交叉引用再走共享 spool（D:/tools/rea-snapshots/rea-job.mjs，不单开冷桥，切换目标前查共享会话）。开工核 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。未登记线索（仅供定位，不得直接引用入档）：.local/menu-text-20261205/ctor-6f0ae290.asm、ctor-6f0b37d0.asm。
- Q1 要答（写码窗所需输入输出，取自第 106 轮未决①）：体＝ctor FUN_6f0ae290（工厂 EDITBOX[10]=0x6f08e830；对象 0x274B）；(a) +0x254 文字帧的字号／字体柄写方——ctor 内有无对它调 FUN_6f09cea0（字号）／FUN_6f09ce60（SetFont）或直写 +0x34/+0x30，缺省则走屏字体下行传播（FUN_6f09b8e0）；(b) +0x254 的 JustV／JustH 与主色（FUN_6f0aa210×2 的目标帧）；(c) +0x250 容器的 ctor 侧锚／尺寸与类；(d) FUN_6f0bd8a0×4 各站的目标帧／槽／相对帧／偏移；并答光标 x 的前缀宽重锚 FUN_6f17fb90 以什么为输入（字号同 (a)）。
- Q2–Q4 要答：Q2 CMenu 项帧类、项内文字帧的对齐／内缩／字体来源（E-0315 事实④只记 CMenu::Layout 几何）；Q3 FUN_6f0999d0 的递归终止条件（屏缺省档是哪一档、取自哪里）、CTextButtonFrame ctor FUN_6f0b2010 对内建文字帧写 inner+0x30 |= inner+0x34 | 2 的语义与内帧父指针挂接；Q4 0x6f0db5c0 内环的逐码点步进式（输入取字体度量表的哪些字段）。
- 红线：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道（字节级调用站扫描＋执行台）并留脚本；运行期读数只写配方不执行；不解释读数、不做视觉判读、不调参数。交付形＝每问给「可落码分支／仍阻塞分支」＋落码契约＋验收向量（预期值进摘要，供写码窗机械解析）。
- 登记：既有面的收窄追加到原条目详情档文末（e0315／e0108／e0331），成新面才登新 E-ID——登记前 git show HEAD:docs/EVIDENCE.md 核末号（现 E-0332）并确认 docs/evidence/ 无同号未跟踪件，撞号按先认领先提交保号、后到让号；索引行字数纪律见 EVIDENCE「登记格式」。
- 产出：详情档增补节＋EVIDENCE.md 索引行（跑 evidence_index_format 须绿）＋探针入 evidence/parsers/、摘要入 evidence/summaries/（--write 双跑同哈希、--check 逐字节一致）＋TRACKS.md TR-GLUE／TR-FONT 前沿各一句＋菜单台账一节（收班时追加，追加前重读末节〔现第 106 轮〕，先落保号后到让号）。
- 撞面：零 crates/；与对局线各窗零交集。验证只跑 evidence_index_format，任务记录如实写聚焦口径（全量未跑）。
```

### DOCS-W：冷文档账目窗（不跑任何全量门、不动台账）

```text
你是 DOCS-W 窗：文档账目窗（零 crates/ 改动、零取证、零 REA job、零新 E-ID、零 War3.exe 启动、零全量门）。只改状态句与索引句，逐句注明来源；不做台账代录（多窗期各台账末节在动，代录挪到多窗期结束后的账目窗）。任务记录=.zcode/plans/docs-w-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；其中「验证」段要求跑全量门的句子，按 2026-12-05 12:15 用户令（AGENTS.md／CLAUDE.md「多窗口开发不要全量跑」，提交 07ec75a9）不执行——本窗只跑 evidence_index_format；开工与收班前先 git log -3 --oneline 并重读 AGENTS.md 用户令段（令会在会话中途入库）。本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。本机替代：公共段「开工 1」所指记忆文件 war3rs-window-common-prompt 在本机不存在——不要为此停工，也不要凭印象补纪律；公共纪律以 AGENTS.md、docs/COLLABORATION.md、evidence/README.md、docs/EVIDENCE.md「登记格式」为准并照做，另读本机记忆目录 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-bee2c3fd190aabcd\memory\ 下的 parallel-window-coordination-gotchas.md、shared-doc-blob-eol-window-stage-trap.md、war3rs-window-m-test-race-traps.md、python-heredoc-edit-gotchas.md、reread-agents-orders-land-mid-session.md。仓库根＝E:\MigratedData\WorkCode\CodeGame\war3rs；构建环境以本机实跑为准。

- 开工先核：下列每条在开工时的 HEAD 上仍成立才改（今天他窗已动过 TRACKS 多句：TR-GLUE 前沿⑥、TR-FONT 前沿、TR-BATTLE「台账末节索引」行已到 R99）。
- ① docs/TRACKS.md「台账末节索引」菜单行末节「第 66–96 轮」→ 按菜单台账实况（现末节第 106 轮）改述。
- ② TRACKS 总览 TR-RENDER 行「①层表装载写方+②+0x78 沿留」与世界渲染台账 w44⑤／⑪ 的闭合记载相抵——以详情档与台账为准核对后改述。
- ③ TR-BATTLE 总览行与前沿行「文件面外牵连 PlaceRandomUnit 阈值折回撤除待裁决」疑过时：script_runtime/unit_attrs_natives/q5_q6.rs:747 现为「不再折回」，落自 ec92a2b0（R85）——核对提交归属后改述；若裁决确实还没回，只改成「已落码、裁决未回」的事实句，不替用户裁。
- ④ docs/PROJECT.md:68、docs/EVIDENCE.md:16、README.md:5 三处「菜单像素面以用户 2026-11-27 目测第 58 轮包『还是有差距』为准」，而 TRACKS TR-HARNESS 行与菜单台账各节记有 2026-11-28 起的后续回执（「现在很好了」等）——按台账原文并列各条回执的对象（哪一屏、哪个包、哪天）后改述，不折算完成度；「没有任何功能面通过原版一致性验收」结论句一字不动。
- ⑤ TRACKS TR-FONT 前沿行写「新套件 menu_text_emission_e0315 7/7」，而菜单台账第 106 轮、M-TEXT-W 任务记录、e0315.md 消费注记三都是 8/8——以实际套件为准（可跑 cargo test -p war3 --features fontraster --test menu_text_emission_e0315 取数）后统一。
- ⑥ README／docs/ARCHITECTURE.md／matrix.md 的「下一刀」句按实况同步（菜单线＝用户对新包的目测回执＋文字面取证；对局线＝单位动画链写码在途、boolexpr 未接项 U1／U4／U5）。不改读数。
- 撞面：共享文档只动上述几句，提交前重取 HEAD、只改自己那句（他窗在途增量不卷入）；EVIDENCE.md／TRACKS.md 走「HEAD＋仅本窗增量」blob。验证：改了 EVIDENCE.md 就跑 cargo test -p war3 --test evidence_index_format 须绿；此外除⑤取数那一次外不跑任何 test／build。产出：任务记录列每处改动的前后句与来源。
```

### HUD-EV（可加开）：对局线·取证（对局 HUD 深层）

本机前置已满足（unicorn 2.1.4 在 `.local/pylib`，selftest 10/10）。与在途 UANIM-W 及 BOOLEXPR-2 共用对局台账，建议错峰收班。

```text
你是 HUD-EV 窗：纯取证，对局线——对局 HUD 深层取证班（用户进入对局后直接看到的面；现多处「已落码待验」但有证据洞）：Q1 资源栏（黄金／木材／人口／食物）setter 体与累加域——E-0209 未决沿留①（docs/evidence/e0209.md 约 433 行：setter 体 6f38d250／6f38d400、FUN_6f039860 上界、DAT_6fbe{6574,6578} 累加域未取证，产品只记实参不回写累加）；Q2 小地图绘制体与点击／拖拽换算（无专档）；Q3 肖像／单位信息帧取图与刷新；Q4 血条渲染发射体——E-0264 未决①（docs/evidence/e0264.md 约 96–98 行「血条渲染发射体仍=未决①」）与 E-0314 已落的「生命值／法力／血条」族 4 名 native 的呈现侧衔接。零 crates/ 行为码（语料测试可加，MPQ 缺席时 skip）、零 War3.exe 启动／attach、零 REA job（零桥 capstone＋uc_emu32）。任务记录=.zcode/plans/battle-hud-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；其中「验证」段要求跑全量门的句子，按 2026-12-05 12:15 用户令（AGENTS.md／CLAUDE.md「多窗口开发不要全量跑」，提交 07ec75a9）不执行——本窗零 crates/ 触碰，只跑 evidence_index_format；开工与收班前先 git log -3 --oneline 并重读 AGENTS.md 用户令段（令会在会话中途入库）。本节未列的纪律以该档、AGENTS.md、docs/COLLABORATION.md 与项目记忆为准。本机替代：公共段「开工 1」所指记忆文件 war3rs-window-common-prompt 在本机不存在——不要为此停工，也不要凭印象补纪律；公共纪律以 AGENTS.md、docs/COLLABORATION.md、evidence/README.md、docs/EVIDENCE.md「登记格式」为准并照做，另读本机记忆目录 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-bee2c3fd190aabcd\memory\ 下的 parallel-window-coordination-gotchas.md、shared-doc-blob-eol-window-stage-trap.md、python-heredoc-edit-gotchas.md、reread-agents-orders-land-mid-session.md。仓库根＝E:\MigratedData\WorkCode\CodeGame\war3rs；构建环境以本机实跑为准。

- 查库先行：docs/evidence/ 全文与 evidence/summaries/ 按小写屏名／帧名 grep（minimap／portrait／resource／gold／lumber／food／upkeep／healthbar）——E-0209（39 类帧族与注记四~八）、E-0255（背板四态／结果码域／资源→HUD 文本链，消费注记一二）、E-0223、E-0314 T 系列（血条四函数）、E-0245（资源／人口／科技四族容器格 state+0x80+i*0x10）、E-0264、E-0311 Q6（多面板与 HUD 状态机）；命中即引不重取。
- 要答（每问给「可落码分支／仍阻塞分支」＋落码契约＋验收向量）：Q1 资源值从容器格到 HUD 文本帧的写方全集与格式化、累加动画（若有）、与四态背板的联动；Q2 小地图绘制体（地形／单位点／视野遮罩／相机框）调用序、世界↔小地图像素换算、点击与拖拽换算；Q3 肖像的模型／图标取图链与选中变化刷新；Q4 血条发射体（quad 尺寸／颜色分段／显隐门／缩放）及其与 E-0314 已落 4 名 native 的衔接点。
- 红线：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道（字节级调用站扫描＋执行台）并留脚本；运行期读数只写配方不执行；不解释读数、不做视觉判读、不调参数。新面新登 E-ID：登记前 git show HEAD:docs/EVIDENCE.md 核末号（现 E-0332）并确认 docs/evidence/ 无同号未跟踪件，撞号按先认领先提交保号、后到让号；既有面的收窄追加到原条目详情档文末。索引行字数纪律见 EVIDENCE「登记格式」。
- 产出：详情档（新 E-ID，或 e0209／e0264 的增补节）＋EVIDENCE.md 索引行（跑 evidence_index_format 须绿）＋探针入 evidence/parsers/、摘要入 evidence/summaries/（--write 双跑同哈希、--check 逐字节一致）＋TRACKS.md TR-BATTLE 挂号一句＋对局台账一节（收班时追加，追加前重读末节〔现 R99〕，先落保号后到让号）。
- 撞面：零 crates/；与 UANIM-W（在途）／BOOLEXPR-2 共用对局台账与 TRACKS TR-BATTLE 节，建议错峰收班；e0264.md 里 E-0332 的勘误候选句不改（归 UANIM-W 消费注记处置）。验证只跑 evidence_index_format，任务记录如实写聚焦口径（全量未跑）。
```

## 候选池（不同时铺开，按需取用；第十批候选池其余条目沿用）

对局线取证（零桥， unicorn 已就绪）：
- E-0332 静态可达未决 EV2：未决②精灵旗标 0x4000000 写方与 animProps 装载来源、⑤未执行向量四项、⑧非单位归属站请求语义——建议 UANIM-W 收班后开（避免同改 e0332.md）。
- E-0211 增补Z 沿留 EV2＋U2：②q 缓存粒度（FUN_6f03a760／6f03a780）、③FUN_6f1bfac0 状态码语义、⑤FUN_6f266f90 内部（即 U2 的 `Condition(null)` 路）、⑥CTriggerWar3 槽 8 转调体、⑦TriggerClearConditions／TriggerRemoveCondition 体、⑧内建触发器挂接链——建议 BOOLEXPR-2 收班后开。
- 单位呈现深层：E-0264 未决①–⑩——可与 HUD-EV 合班。输入链：E-0262 未决 1–7＋对局内热键面。录像：E-0214 未决①。胜负判定深层。E-0254 未决①..⑥。粒子物理／绘制（E-0313 未决 U-1..U-3）。R96 移交五条与 U-AIC2–U-AIC4。

对局线写码：
- R87 派刀③：`GetPlayerController` 读序缺省——待用户裁决后开。

菜单线：
- M-TEXT-2（写码，第 106 轮转出）：M-TEXT-EV 收班后消费——编辑框出字与光标、展开菜单项文字、通用父链与战役下拉标题、fit_game_creator_text 真测；产品侧通道 `RuntimeTextMap` 与共享测量句柄已备，接线点见第 106 轮未决①③⑤⑥⑦。
- 装载屏逐帧耦合：先取证后写码（证据面＝E-0271 未决③④＋E-0238「帧节拍来源」沿留＋E-0212；产品现状＝bin/game_client/main.rs 同步 `LoadSession::run()`，行号以当前文件为准）。LanIngameEvent 总装写码窗。E-0287 消费（索引仍「未开发（处置改判解锁）」）。E-0273 余 C 类屏。E-0331 未决①③；Campaign `[+0x3d4]`；CJK 字形步进差；e0224 新未决 i／j／k；E-0161；E-0217／E-0294 未决。以上开前按「任务书前提须对本仓核实」逐条 grep。
- 菜单线六文件拆分（纯重构，方法照 split-modules-20261204.md）：当前 menuflow/runtime.rs 3479、lan_net.rs 2549、menuflow.rs 2344、window.rs 1566、assemble.rs 1495、lan.rs 1420 行。时间上现在可开（菜单线只有取证窗），与 M-TEXT-2 及任何菜单写码窗互斥；但纯重构最强的验证是全量门，多窗期只能跑菜单域定向套件——是否接受由用户定。

世界渲染／资产：沿第十批（J6 运行期像素对拍、桥热后补待桥 43 体、E-0305 未决①–④、E-0298 未决④、E-0212 残项④、E-0234 勘误候选回写、E-0152、E-0326 未决②运行时挂载）。

运行期只读探针（须用户明示批准，窗口模式＋离屏）：沿第十批（E-0211 增补Z 六条、E-0332 未决④、运动线最小 2 项、E-0160、E-0234⑧）。

工程债：
- ITEM2 域四文件与 render/particle2.rs 拆分——BOOLEXPR-2 A 段会动 item_natives.rs 一站，该窗收班后再开。

多窗期结束后一次性补（须你下令才跑全量）：
- HEAD 全量门读数（基点 `70213a2f` 之后七笔代码提交，逐套件对账 GATE-V；既有红只应有一例 menu_panel_alpha_fix_e0307 part#13，重钉待裁决，照实留红）；菜单台账代录两节；桥级台账复核。

## 总验收（定向口径）

- 写码窗（UANIM-W／BOOLEXPR-2）交实际 API、证据向量、行为边界与定向套件实际输出，并注明「全量未跑（多窗口令）」；既有向量没有被改绿，被证据推翻的旧锚逐处注明依据；仍阻塞分支与未决项如实登记，Pending 没被抹掉。
- 取证窗（M-TEXT-EV／HUD-EV）交「可落码分支＋仍阻塞分支」，每条结论带地址或实值出处；新探针与摘要双跑同哈希。
- 账目窗（DOCS-W）交每处改动的前后句与来源；结论句一字不动。
- 总控核对：共享文档没有回退他窗的行、台账没有重号、`evidence_index_format` 绿；三本台账末节与 TRACKS「台账末节索引」一致。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
