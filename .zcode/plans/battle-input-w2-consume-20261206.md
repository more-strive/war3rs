# INPUT-W2 窗任务记录：E-0335「增补（INPUT-EV3）」三件消费（2026-12-06）

- 窗口身份：对局线纯消费写码窗（补位二十二）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 › INPUT-W2」。权威契约＝`docs/evidence/e0335.md`「增补（INPUT-EV3）」Q4／Q1·Q3／Q2 三节与「收窄登记与勘误候选」节；验收向量＝`evidence/summaries/e0335c-input-ev3-{emu,static}.txt`（emu 22 检：A1–A5/B1–B8/C1–C8；static 107 检）；探针 `probe_e0335c_input_ev3_{static,emu}.py` 为转录依据（`--check` 复跑核在验证节）。
- 开工基线：HEAD=`fa182115`（对局台账末节 R119）；收班时 HEAD 前移多笔（FXENV-W 三笔 R120〔e03c698f＋513dba97＋4bd9b934〕、MENU-EV3 两笔〔cdba4aab＋e684273d〕等，均零本窗文件面交集——game_input 面开工 grep 与收班 `git log fa182115..HEAD -- crates/` 双核零碰撞）；共享文档 blob 全按提交时 HEAD 重建。目标二进制哈希＝本窗零取证零启动（纯消费），证据面以 INPUT-EV3 在档 sha256 `e04d1716…0c3a` 承接（探针 --check 见验证节）。
- 号位账：开工时对局台账末节 R119；班中 R120（FXENV-W）/R121（FXENV-EV3，7eb3ede3）/R122（BOOLEXPR-4，838eb447）/R123（HUD-W3，d3dae25d）/R124（UANIM-W4，704161cc）相继先落保号——本窗按提交那一刻 HEAD 末节顺延取 **R125**（追加前重读核定；自家落库文档内嵌号位全文 grep 同步：台账节头/TRACKS 三处/commit 消息/任务记录/两份增量档）。

## 落码三件

- **(a) 比较器真值收口（Q4；向量 A1–A5）**——`game_input/pickup.rs`：
  - 新增 `comparator(a_d2,b_d2)->i32` 纯核：`a.d²>b.d²→+1`，否则一律 −1（等距 A3／a=NaN 无序 A4／±0.0 等值 A5），永不返 0——emu 五向量逐条对拍在新套件 S2（want 值＝摘要行 `want=` 与探针 `cmp_vector` 实参双源交叉钉）；b=NaN 路＝指令语义推导（comiss 无序 seta=0→−1），摘要无此向量未加断言只注记。
  - `pick_nearest` 撤 `partial_cmp().unwrap()`（旧形对等距返 Equal、遇 NaN panic——两点与 Q4 真值相悖）：改返 `PickupScan{nearest, nan_unplaced}`——有限 d² 按 [`SortStability`] 显式输入近优先排（等距序仍由它定＝维持；qsort 0x6f881240 实现未取证）；**d²=NaN 条目单独成组**（`nan_unplaced` 输入序保留——引擎落位未取证不冒充排序产物；INPUT-W2 表示法登记，红线＝零 panic、NaN 不落猜位）；有限域排序闭包 None 支不可达（NaN 已分组）映射 Equal（与 A5 等值同语义）。
  - `SortStability`／`FN_COMPARATOR` 文档注释按 Q4 改写（等值两向皆 −1→序由 qsort 实现定＝未取证→显式输入维持）。
- **(b) 键表走查改判＋注册体（Q1/Q3；向量 B1–B8、C1–C8）**——`game_input/ability_button.rs`：
  - 平铺节点切片「首个同键节点定谳」形撤除（与走查体逐句相悖）——旧 `dispatch_walk`／`WalkStep{Hit,Unlinked,Miss}`／`KeyTableNode{alive,vt}` 退役，改 **`KeyTable` 容器模型**（环形桶＝Vec 桶序承载〔单元素桶＝node[0] 自环同形状〕＋`walk_depth` 深度计数（容器 byte0）＋`bucket_keys` 桶键数（word[+2]））：
  - `register`（0x6f056b10 逐句）：桶掩码下标 `byte[a+1]-1 & key`；空桶首插（自环形状）；非空插桶头后；节点四域落位（next 由容器承载）；同 key 命中→[node+8] 换持（retain 新→release 旧——B8 同 obj 形两序同效，异 obj 序未单列向量＝模型承载并注记）＋+0xc 重写＋跳过首节点钩；未命中新建→首节点钩 0x6f0566b0（word[+2]+1；byte0==0→扩容检查触发）——**扩容体 0x6f055fd0 迁移逐句未取证：只落触发条件不实现扩容（桶集维持 1 桶＝emu byte[+1]=1 形），登记**。
  - `walk`（0x6f056340 逐句）：入口钩 inc→目标桶环形走查（**命中不即停——整桶走完**；每命中＝[事件+8] 注册码改写（站 0x6f056446 写段）＋slot3 调用＝`Slot3Handler` 显式回调 (obj, 改写码)——虚调用不冒充；返回＝任一 handler 返非零累积）→出口钩 dec→游标拆卸段批摘（引擎＝遭遇站即摘，模型批摘——处理器不可触表遍历序稳定，对向量面同效，注记）；**死节点（obj==0）摘链门＝walk_depth==1（顶层）才摘、嵌套只跳过**（C7/C8 双向）；深度归 0→`resize_check` 到达旗（word[+2] 对比语义＝引擎实现域未取证，只承载「检查到达」）。非匹配键死节点的逐节点死门序＝同门承载（C7/C8 向量为匹配键形，测试 `s4b_dead_gate_per_node_derived_shape` 名称标明衍生形）。
  - slot5 三形状：`Slot5Host::slot5`（0x6f056300——[this+8]==0→None〔引擎返 0 形〕；lock inc→walk→dec；归零→slot0 显式回调）；`slot4_forward`（0x6f0562e0——key=[事件+8] 现值·槽 0x14）；`alias_thunk`（0x6f0991f0——[事件+0xc]=this 戳记→转 slot4 形）；`WalkEvent{code, stamp_c}` 事件域承载。
  - slot5 注册序 12 站全表落档常量：`SLOT5_REG_E8_STATIONS=12`（E8 恰 12 站全表＝CButtonFrame/CCheckBox ctor 各 1〔E-0108 注册对〕＋CGameUI ctor 六自注册＋wf ctor 四注册；数字自 e0335.md「收窄登记」行机械抽取）＋`SLOT5_REG_PUSH_STATIONS` 11 push 站（静态摘要 Q3 行逐项解析对拍）＋`WF_SLOT2_CALL_SITE`/`WF_SLOT2_VT_OFF`/`CGAMEUI_INIT_HANDLER_PUSH_SITE`＋`MODE_OBJECTS_IN_REG_CHAIN=false`（模式对象不入注册链）。
- **(c) 三目标全局写站与 setter 纯核（Q2；静态字节钉级）**——新子模块 `game_input/input_targets.rs`：
  - 五全局 12 写站清单（`CAPTURE/TAKEOVER/ACTIVE/FOCUS/KEY_BROADCAST_WRITE_STATIONS`＝`WriteStation{site, body, WriteForm}`；WriteForm 四形 StoreEcx/StoreEax/StoreEsi/StoreZero）——(全局, 站, 字形) 12 项与 static 摘要 Q2 行逐项对拍（字形判据＝摘要（…）形文本转译）。
  - 六个 setter 纯核（**静态转录级＝无执行台向量，控制流按 Q2 档文与 e0334 未决8 原文转录**）：`capture_set` 直写（0x6f09c750）；`capture_cond_clear`（FUN_6f09ddf0——现值==实参才清 0）；`takeover_set`（FUN_6f09cf40——实参≠现值才动：旧≠0 通知 [旧+0x8c]→写→新≠0 尾跳通知 [新+0x88]＝slot35/34 对）；`active_set` 直写（FUN_6f09cfd0 槽7 体——E-0244 ⑥ 写站域在档，**通知面未在档不造**）；`focus_set`（FUN_6f09cee0——target==old no-op；旧≠0 通知 [旧+0xa0]（slot40）→写→新≠0 尾跳 [新+0x9c]（slot39）＝e0334 未决8 引用不重取）；`focus_cond`（FUN_6f09cf10——arg≠0→setter(this)；arg==0→全局==this 才清）；`key_broadcast_set`（FUN_6f09c9f0——旧≠实参才动：旧≠0 [旧+0x74]（slot29）→写→新≠0 [新+0x70]（slot28）→清缓存 [0x6fbb9e18]（站 0x6f09ca17））。
  - 通知对＝「通知调用序」显式输出（`NotifyCall{obj, vt_off}` 清单）零伪造调用；`cell=None≡0` 归一。9d88 缓存清分支归属＝Q2 档文整序列门内承载（字节站不证分支结构——注记）。拆除体 FUN_6f098f50（条件清外调站 0x6f098f5e）与复位体 FUN_6f099040 一带（9d88 清站 0x6f09905b）落锚不接；**不接调用方、不改读方**（`router_arms` 生效序 80＞90＞8c 与键链 9d7c＞9d98＞9d94＞9d88 显式输入维持）；菜单线 `glue/evtchain.rs` 拆除四联清承载不动（只读）。

## 勘正消费（Q2 勘误候选两条）

- FUN_6f3afe40「按钮重绘」→「rec 方法（arg0==0 释 [rec+0x6d4]）」两处注释改述：`ability_button.rs` 模块头（原 31 行一带）＋`layout_anchors.rs` `FN_BUTTON_REPAINT` 单行注释（任务书限定后者只许改这一行；常量名不改避免波及消费方，只勘注释）。
- 「slot6/7 包装 0x6f09c9f0」：开工 grep src（`6f09c9f0`/`0x6f09_c9f0`/`slot6/7`）**零命中**＝产品无承载面可改（措辞只在 e0335.md 原文，勘误候选已在其增补节登记，本窗不改证据原文）。

## 测试面

- 新套件 `tests/battle_input_e0335b.rs`（S1 摘要身份与解析器自检〔sha256＝LF 归一哈希钉——隔离树 git archive 检出形免疫，ATTRPUB-W 口径〕；S2 比较器 A1–A5〔探针 cmp_vector 实参表＋摘要 want 交叉钉＋域序 prologue 字节解〕；S3 注册体 B1–B8 形；S4 走查体 C1–C8 形＋s4b 死门衍生形；S5 slot5 三形状＋12 站注册序解析；S6 写站 12 项对拍＋setter 纯核静态语义；S7 拾取 NaN 分组表示法）——预期值全机械解析（摘要 want=／探针实参／b"…" 字节门／e0335.md·e0334.md VA 行 hexes/fun_vas 抽取），不手抄。
- 既有套件 `tests/battle_input_e0335.rs` 两处改锚逐处注明依据：S5 走查行（dispatch_walk→KeyTable 模型，INPUT-EV3 Q1/Q3）、S7 拾取行（pick_nearest→PickupScan，INPUT-EV3 Q4）＋新增 `RefTallyB` 回调台账；lib 内嵌测试同步（pickup `pickup_distance_and_nearest` 改锚＋`comparator_truth_shape` 新增；ability_button `dispatch_walk_contract` 改容器模型＋`RefTally` 台账）。
- `game_input.rs` 挂载 `pub mod input_targets` ＋ re-export 更新（ability_button 新 API 族＋input_targets 全量＋pickup comparator/PickupScan/PickupOutcome——最小改）。

## 验证（隔离树实际输出）

- 隔离树：git archive `4bd9b934`＋本窗 7 文件叠置、独立 CARGO_TARGET_DIR（`.local/input-w2-20261206/target`）、testdata Junction；**班中换基四度**＝SPLAT-W（42f6785e，render 面）→BOOLEXPR-4（838eb447，script_runtime 面）→HUD-W3（d3dae25d／35370aa4，game_hud 面）→M-MISC-W1（c7e1af11，glue/fdf/lmjoin 面）——每次均为与本窗 game_input 面零交集的 crates/\* 前移，按取数基守卫 `git diff 旧基 新基 -- crates/ | patch -p1` 打进树＋7 文件重同步后重验；另有 M-MISC-W2 三笔（1d12f15c 收口）落库后终轮验于该基；提交序列 `git diff --quiet <终基> HEAD -- crates/ Cargo.toml Cargo.lock .cargo` 终核。
- **定向套件终数**：〔换基前全轮·基 4bd9b934＋本窗 7 文件〕lib 内嵌 **909/909**（含本窗改锚的 pickup_distance_and_nearest／comparator_truth_shape 新增／dispatch_walk_contract 容器模型改锚）＋battle_input_e0335 **10/10**（S5 走查行/S7 拾取行改锚后全绿）＋game_input_e0094_e0213／input_mouse_click_e0174_e0244／input_route_e0094_e0174_e0117／window_observer_e0133／window_dispatch_e0094／window_pump_e0104／glue_controls_e0108／glue_evtchain_e0101／evidence_index_format 逐套件 ok 零红；〔换基后·基 85d1eea7（SPLAT-W render 面并入，与本窗零交集）〕battle_input_e0335 **10/10**＋battle_input_e0335b **9/9**＋evidence_index_format **5/5**＋native_coverage_audit_e0211 **15/15**＋lib `game_input` 过滤面 **50/50**（860 其余 lib 测非本窗域——game_input 交叉引用面 65 处全为未改 API，前基全轮 909/909 已证）。
- **native_coverage_audit_e0211 前后两表一致**：base（纯 4bd9b934）与换基后（85d1eea7＋本窗）各跑一次（--nocapture），族表＋拒因直方图逐行抽取比对＝**102 行逐字相同**（本窗零 native 表触碰）。
- `cargo check -p war3 --all-targets`（隔离树）＝换基前后各 **EXIT=0**（后次＝与 SPLAT-W 代码并集编译证明，5m04s）。
- 单文件 rustfmt --edition 2021：七文件全过；**game_input.rs CRLF 形按字节核不动**（HEAD blob CR=917＝盘面 CR=928 行全 CRLF——rustfmt/edit 曾翻成 LF，收班前已按 HEAD blob 形回写，diff 16+/5-＝纯内容增量）。
- 探针复跑核（转录依据完好性）：`probe_e0335c_input_ev3_static.py --check`＝**107 PASS / 0 FAIL**、emu＝**22 PASS / 0 FAIL**。
- evidence_index_format 权威跑＝另建最新基树（tree2：7eb3ede3 时点先跑 5/5→838eb447 时点 5/5→1d12f15c 收班终版 blob 置入复跑）＝**5 passed / 0 failed，EXIT=0**（验证本窗索引行增补与台账 R123 节的行尾/字数/链接守卫全过）。
- 换基链如实＝4bd9b934（首批全轮 909/909＋12 套件）→85d1eea7（SPLAT-W render 并入，零交集 patch 重验）→838eb447（BOOLEXPR-4 script_runtime 并入）→35370aa4（HUD-W3 game_hud 并入）→c7e1af11（M-MISC-W1 glue/fdf/lmjoin 并入）→1d12f15c（M-MISC-W2 三笔收口并入）——四次并入各零交集 patch 重验决定性集全绿；终值（1d12f15c 基）＝battle_input_e0335 10/10＋battle_input_e0335b 9/9＋evidence_index_format 5/5＋native_coverage_audit 15/15＋lib 过滤面 50/50＋check EXIT=0——两次换基 delta 均与本窗文件面零交集（SPLAT-W render/terrain_cliff_*；BOOLEXPR-4 script_runtime/tick_exec＋battle_boolexpr 测试），`git log fa182115..HEAD -- crates/` 收班双核 game_input 面零碰撞。
- 环境注记：base 轮 lib 一红＝`menuflow::lan_net::host_advertise_and_client_discover_join_chat_over_loopback`（回环 6112 被用户 war3.exe〔PID 35848〕占＝在档环境红，不改测不杀进程）；后续轮该测自行转绿（用户 war3 退出后 6112 释放）——非产品红、非本窗面。
- 过程事故如实（套件侧修正，非产品码）：首轮 battle_input_e0335b 2/7——①编译两处（cmp_vector 实参闭包借名 E0505、异构数组字面量 E0308）；②解析器五类（「node+0xc」行内 0xc 先吃 first_hex→改末位/锚后子串、cmp_vector 名后逗号空段、粘 token「域序（55」改（…）内取段、`E8 恰`后空格漏跳、form_probe 字节边界）；③测试期望两处（B8 同 obj 换持 release 同值入账、s4b 死门不拦活节点命中→hits 非空）。产品码（pickup/ability_button/input_targets）零改。另＝换基后整轮跑（13 目标全执行）遇多窗并发编译 thrash（lib 测执行 405/909 处运行 2h+ 未完——本机 2C 多窗共享，非码错），裁决＝杀本窗测试阶段进程（编译产物完好，taskkill //T 仅杀自家树）改跑「决定性缩减集」（上条换基后数字），全轮 909/909 留前基记录；杀进程前 `git log -3`＋AGENTS 用户令段重读照做。
- **全量未跑（多窗口令 2026-12-05）**。

## 收班

- 主提交＝**961956a07dd**（files changed=12 回读核对＝7 码/套件件＋任务记录＋四共享文档 blob〔e0335.md/e0335 增补节/EVIDENCE E-0335 行/TRACKS 三处/对局台账 R125 节〕，+1946/−122 零卷入他窗件）；共享四文档 disk==blob 字节一致 4/4（window_stage 自动对齐无 SKIP 残留）；号位终值 R125（班中 R120–R124 五窗相继先落）。
- 隔离树清理＝testdata Junction 先摘、tree2/target 已 rm、tree 目录本体因会话 shell cwd 句柄占用暂留 .local（git 忽略域零污染——会话结束后可 rm；tree 内 testdata Junction 已摘零重解析点残留）；.local/input-w2-20261206/ 留小档（blob 构造脚本 build_blobs.py＋增量四件 note2-＊＋驱动 run_tests.sh/commit.sh＋提取器 extract_audit.py＋日志与审计表基/终各一份）作账目复现记录；探针/摘要（INPUT-EV3 四件）不动。
- 验证终态（末基 c697240b）＝四套件 39/39＋lib 过滤面 50/50＋check --all-targets EXIT=0；审计两表 102 行逐字同（base 4bd9b934 表 vs 末基表）；换基链七基全绿（4bd9b934/85d1eea7/838eb447/35370aa4/c7e1af11/704161cc/c697240b——每基 landing 均与本窗 game_input 面零交集 patch 重验）；evidence_index_format tree2（1d12f15c 基＋终版 blob）5/5。
- 全量未跑（多窗口令 2026-12-05）。下一窗入口＝INPUT-W3（沿留移交清单见 e0335.md 消费注记二与对局台账 R125 节）。

