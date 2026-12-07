# 后续并行开发提示词（2026-12-04 第十一批·瘦身版）

用途：由 03:05 定时派工控制器按当时的开发进度分析生成，用户复制到独立开发窗口或由控制器直接开窗。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。

**快照（2026-12-04 03:05–03:15 只读盘点）**：本机 main＝`4c0cc79f`，origin/main＝`7b0fc312`（本机领先 1 笔＝RNG-EV 的 `4c0cc79f` 未推送）。最近一次全量门实测＝AI-DRIVE-W R82 隔离树（基准 `1c8edd83`＋本窗文件）：359 块 3810 过／1 败，唯一红＝`menu_panel_alpha_fix_e0307` WARP 基线（WARP-BISECT-W 第 103 轮已判为 `45c1a4df` 引起的证据驱动漂移，重钉待用户裁决）。桥级台账最近读数仍是 `12a61a17` 的 TableUnsupported 40 名（物品 33／地形 2／其他 5）。主目录工作树含他窗未提交改动：LAN 子屏消费窗的在途码（`menuflow/`、`glue/lansession*`、`glue/mapinfo*`）与 ITEM2-EV 的在途文档（`docs/evidence/e0309.md` 增补五、对局台账 R81、索引行）；两窗与 RNG-EV、STOPMAP-W 都在 12-04 00:16 同时中断。

前件＝`parallel-development-prompts-20261203.md`（第十批：GREEN-W／WARP-BISECT／DOC-W／AI-DRIVE-W／RNG-EV 已收班，ITEM2-EV 中断于提交前，STOPMAP-W 中断于开工后，LAN-INGAME-W 因与 LAN 子屏窗同文件撞面暂缓）＋对局台账 R82（AI-DRIVE-W 空洞 G1–G12）与 R83（RNG-EV 终裁）。**每窗先读 `.zcode/plans/dispatch-template.md`「窗口公共段」并照做**；下面每窗只写增量。

## 派工前须知（本节不贴给窗口）

- **待用户处理（控制器不代做）**：①ITEM2-EV 中断于提交前，全部产出在工作树未提交（探针 47/47、136/136、索引格式 5/5 已跑完）——续跑或人工核对后提交；②STOPMAP-W 中断于开工分析后——续跑；③LAN 子屏消费窗（会话标题「git pull」）中断，未提交改动留在工作树——续跑或收口后，第十批的 LAN-INGAME-W 才能开；④RNG-EV 的 `4c0cc79f` 未推送；⑤WARP 基线重钉（菜单台账第 103 轮未决）。
- **本批三窗**：RNG-SWAP-W 是唯一写码窗（换核牵连全库回归，须独占写码，它收班前不开其他写码窗）；AIDRIVE-EV、REMAIN7-EV 是零构建取证窗，可同开。
- **ITEM 消费窗（契约 I20–I24）本批不派**：证据还在 ITEM2-EV 的工作树里未提交，等①处理后再派。
- **共享文档**：对局台账、`docs/EVIDENCE.md`、`docs/TRACKS.md` 的工作树里有 ITEM2-EV 未提交的行，各窗提交一律从 `git show HEAD:path` 出发只加本窗增量。

### RNG-SWAP-W：对局线·写码（JASS 随机核换对——E-0253 增补二纯消费）

```text
你是 RNG-SWAP-W 窗：纯消费写码，对局线——按 docs/evidence/e0253.md 增补二把 JASS 随机核换对：产品 JassRng 的元素下标读法错，真核＝0x6f964e48 随机表的字节偏移读法。任务记录=.zcode/plans/battle-rng-swap-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在当前 main 可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 权威面：docs/evidence/e0253.md 增补二全文（提交 4c0cc79f；本机 main 有、origin/main 尚无——以当前 main 为准）：·1 定谳、·4 核逐句与五种子 32 步向量、·5 初始化、·6 包装、·8「换核写码窗」候选池七条（本增补即契约）、·9 未决。摘要＝evidence/summaries/e0328-um18-rng-static.txt、e0328-um18-rng-emu.txt、e0328-um18-softfloat-vectors.txt；探针＝evidence/parsers/probe_e0328_um18_rng_static.py 与 probe_e0328_um18_rng_emu.py。被作废读法：E-0253 §7 的元素下标读法、E-0269 §6「1088B＝272 dword」表长、GetRandomInt 的「双序含端点」、GetRandomReal 退化门 1.6e-7 与 soft_add(frac, 0.0)。
- 范围：候选池第 1–6 条全落——①script_runtime/jass_rng.rs 换核（与 render::particle2::StormRng、glue/seqreq.rs::SpriteRng 归一单源，glue/seqreq.rs 只改引用不动逻辑）；②补 init(seed) 与 JASS 流初态，JassRng::new(0,0) 零态缺省退场；③GetRandomInt 臂；④GetRandomReal 臂（-1.0f、2.0e-7，算术保持 world_runtime::softfloat）；⑤SetRandomSeed 臂两处（script_runtime/misc_ui_flow_natives/math_str.rs、world_runtime/misc_ui_flow/math_str.rs）；⑥自指钉重钉（tests/jass_enum_rng_e0269.rs 三处、tests/battle_misc_ui_flow_e0328.rs 的 U-M18 偏差钉改回正向）。第 7 条（引擎 45 流与开局补料）后置：只在任务记录登记，不落码。红线：先写测试后写行为码；契约外的值一律不填；换核牵连全库回归，逐条红面判「换核预期偏差改正向」还是「回归」，预期改正向的每一条注明依据节号，拿不准的登记未决不改。
- 验收来源：增补二·4 五种子 32 步向量与末状态、产品自指状态 {1,0x040c181c} 8 步、·6 十行向量与端点沿、softfloat-vectors 摘要（位型）。
- 文件面：crates/war3/src/script_runtime/jass_rng.rs、script_runtime/tick_exec.rs（仅三处随机臂与缺省态一行）、script_runtime/misc_ui_flow_natives/math_str.rs、world_runtime/misc_ui_flow/math_str.rs、render/particle2.rs（仅单源化所需的引用）、glue/seqreq.rs（仅引用）、tests/jass_enum_rng_e0269.rs、tests/battle_misc_ui_flow_e0328.rs、新测试文件；证据侧只在 e0253.md／e0269.md／e0328.md 文末追加消费注记。不碰 menuflow/、glue/lansession*、glue/mapinfo*（LAN 子屏消费窗未提交的在途改动）、docs/evidence/e0309.md 与对局台账里 ITEM2-EV 未提交的 R81 节、menu_panel_alpha_fix_e0307.rs。
- 验证基线：本窗是当前唯一写码窗（独占写码）。主目录工作树含他窗未提交的 crates/ 改动，正式数一律走隔离树（git archive 当前 HEAD＋本窗文件，独立 target，testdata 用 Junction）并注明基准。定向套件（jass_enum_rng_e0269、battle_misc_ui_flow_e0328、新用例＋grep 同域）＋cargo test --workspace --lib＋cargo check --workspace --all-targets＋单文件 rustfmt；收班正式数＝隔离树 ./war3rs.ps1 test、cargo test --workspace --no-fail-fast、./war3rs.ps1 build，任务记录写实际输出（WARP 红未裁决前照实留）。共享文档（EVIDENCE.md、TRACKS.md、对局台账）提交内容从 git show HEAD:path 出发只加本窗增量。
```

### AIDRIVE-EV：对局线·取证（AI 线程驱动路径的证据空洞 G1–G11）

```text
你是 AIDRIVE-EV 窗：纯取证，对局线——把 AI-DRIVE-W（对局台账 R82，提交 cd3edf96）接线时登记的证据空洞 G1–G11 取证闭合，给「驱动路径续接写码窗」铺契约。任务记录=.zcode/plans/battle-ai-drive-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 权威面：.zcode/plans/battle-ai-drive-20261203.md 的「未决项（登记空洞，不投 job）」表（G1–G12，每行有地址、输入、所需输出）与「开工第一步：证据闭合核查」三节；docs/evidence/e0330.md Q2.3 与文末消费注记；在档向量＝evidence/summaries/e0330-ai-natives-emu.txt（其中 Run 整体被钩成替身，只有 A12 与三条静态锚碰到线程路径）。执行台先例＝evidence/parsers/probe_e0330_ai_natives_emu.py、probe_e0330_ai_deep_emu.py（uc_emu32；替身与挂钩的坑见项目记忆）。
- 要答（按表逐行，能闭则闭，闭不了写明缺什么）：G1 Run@0x6f890960 返回码分叉的真字节向量（钩 FUN_6f7e2f60／FUN_6f7e2fa0 令 eax∈{1,2,3,4,5,7}）；G2 ScheduleTimer@0x6f892360 体（所用定时器原语、槽偏移、事件 id）；G3 0x6f8a1ac0 的投递目标与调用序；G4 [0x6fbf1854] 的写站与时点；G5 StartThread@0x6f89dc10 首跑是否同步直跑、满槽第 7 次的副作用；G6 FUN_6f7e2fa0 五参含义；G7 解释器 0x15 臂与 0x6f8a1400／0x6f7e3b90、续跑体 FUN_6f7f1970；G8 FUN_6f7e2f60 第 2 参是否即 run_init；G9 EvalHeroSkill@0x6f892030；G11 对 e0330.md Q2.3 的勘误候选核实。有余量：G10（[0x6fbf1854] 为空时各 AI native 的行为）。最后产出一份「驱动路径续接契约」：返回码→处置、排程、重启、续跑各自的可落码分支与验收向量。
- 红线（取证窗通用）：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道；运行期读数只写配方不执行；桥冷不阻塞，待桥项（伪码／xrefs）如实登记；零 crates/ 行为码；不改 AI-DRIVE-W 已落的产品码与测试，发现其与真字节不符只在增补里列勘误候选。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希，探针 --write 自检不过即拒写。
- 产出与文件面：docs/evidence/e0330.md 文末追加「增补（驱动路径空洞）」；evidence/parsers/probe_e0330_drive_*.py 与 evidence/summaries/e0330-drive-*.txt（新文件）；对局台账文末追加一轮（轮号按末节顺延，提交前重取 HEAD 核对）；docs/EVIDENCE.md 只改 E-0330 行；docs/TRACKS.md 只动 TR-BATTLE 自己那句。不碰 crates/、menuflow/、glue/、script_runtime/（RNG-SWAP-W 在途）。对局台账、EVIDENCE.md、TRACKS.md 的工作树里有 ITEM2-EV 未提交的行——提交内容从 git show HEAD:path 出发只加本窗增量。
- 撞面与验证：与 RNG-SWAP-W、REMAIN7-EV 零文件交集（REMAIN7-EV 的增补落 e0328.md／e0314.md）。改了索引行就跑 cargo test --workspace --test evidence_index_format 须绿；零行为代码不跑全量，任务记录如实写聚焦口径。
```

### REMAIN7-EV：对局线·取证（其余 7 名未取证 native）

```text
你是 REMAIN7-EV 窗：纯取证，对局线——桥级台账里其余 7 名 TableUnsupported native（12a61a17 实测）：事件读取三名 GetAttacker@0x6f1e16b0、GetRescuer@0x6f1e4630、GetConstructedStructure@0x6f1e1d90；枚举包装 ForceEnumAllies@0x6f1e0d10、ForceEnumEnemies@0x6f1e0d50；水面两名 SetWaterBaseColor@0x6f1f7d60、SetWaterDeforms@0x6f1f7da0。目标是给这 7 名的可落码契约（与物品族 I20–I24 落码后，全表 TableUnsupported 即归零）。任务记录=.zcode/plans/battle-remain7-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 查库先行（已有，引用不重取）：docs/evidence/e0328.md 未决 U-M9（ForceEnum 枚举体 0x6f210c20/cb0 只有地址在档）与 U-M11（事件读取三名的匹配臂取值字段），及其消费注记里「jass_tick_exec_e0211_e0231 两处样板随入桥退役」一句；docs/evidence/e0314.md（地形通行与形变 T1–T5；水面两名不在其中）；docs/evidence/e0269.md 增补段补记七与补记九（事件源读侧三 native、Force 族三读——先核与本三名的关系，不重取）。执行台先例＝evidence/parsers/probe_e0328_misc_ui_flow_static.py、probe_e0328_misc_ui_flow_emu.py、probe_e0314_terrain_widget_static.py、probe_e0314_terrain_widget_emu.py。
- 要答：Q1 事件读取三名——各读哪个事件上下文槽／匹配臂字段、空上下文返回值、句柄失效时的行为；与现有 Force 族读侧（e0269）的对应关系。Q2 枚举包装两名——外壳到 0x6f210c20/cb0 的逐句与过滤回调语义，给枚举序向量。Q3 水面两名——写哪个全局或地图数据块、参数到颜色的打包式、SetWaterDeforms 的旗位与默认值；只到写站与数据布局，运行期像素不碰。Q4 有余量——StringHash／S2I 地址冲突终裁：jass/native_table.rs 记 0x6f1f8470／0x6f1f33c0，E-0328 定谳 0x6f1f8450／0x6f1f3390，以零桥字节直读两处定函数入口，给统一建议（不改表，只列勘误候选）。
- 红线（取证窗通用）：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道；零 crates/ 行为码（GREEN-W 入库的 tests/common/native_ledger.rs 会动态取样未取证名，本窗不动它）；脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希，探针 --write 自检不过即拒写。
- 产出与文件面：docs/evidence/e0328.md 文末「增补（U-M9／U-M11 闭合）」；水面两名落 docs/evidence/e0314.md 文末增补；evidence/summaries/ 下新摘要；对局台账文末追加一轮（轮号按末节顺延，提交前重取 HEAD 核对）；docs/EVIDENCE.md 只改 E-0328、E-0314 两行；docs/TRACKS.md 只动 TR-BATTLE 自己那句。不碰 crates/、menuflow/、glue/、script_runtime/、docs/evidence/e0309.md、e0253.md、e0330.md（他窗在途）。对局台账、EVIDENCE.md、TRACKS.md 的工作树里有 ITEM2-EV 未提交的行——提交内容从 git show HEAD:path 出发只加本窗增量。
- 撞面与验证：e0328.md 可能同时被 RNG-SWAP-W 追加消费注记——双方都只在文末追加、提交用 HEAD blob＋本窗增量。改了索引行就跑 cargo test --workspace --test evidence_index_format 须绿；零行为代码不跑全量，任务记录如实写聚焦口径。
```

## 候选池（不同时铺开，按需取用）

- **ITEM 消费窗**（契约 I20–I24）：等 ITEM2-EV 的产出提交后再派；收班后物品族清零并加族级锁。
- **LAN-INGAME-W**（第十批）：等 LAN 子屏消费窗收口（其未提交改动在 `menuflow/runtime.rs`、`assemble.rs`）后再开。
- **AIDRIVE 续接写码窗**：AIDRIVE-EV 收班后，按其「驱动路径续接契约」接 Run 返回码处置、排程、重启、续跑。
- **PRE2-W**（E-0326 未决②，角层与对局单位模型的 PRE2 接入；世界渲染台账 w44 第⑱轮「下一窗入口」）：写码窗，等没有其他写码窗在途时开。
- **AI3-EV**（U-AI 深体：0x6f88f2f0 选址评分核、0x6f890110 扩张权重、0x6f897cc0 节点字段、0x6f89f5f0、0x6f8a7de0 sqrt 分支、0x6f8a9eb0 ping 体、0x6f8ac550 自杀回调体、CAiCaptain 逐帧战术机、0x6f89ad00 case4）：AIDRIVE-EV 没有余量时单独立窗。
- **REMAIN7 消费窗**：REMAIN7-EV 收班后入桥，加全表锁。
- **ERRATA 小件**（文档）：a927d961 审查记录列出的各归属窗勘误（e0198 事实④回写、e0279 勘误(c) 数字对调、e0169.md:86 笔误、U-S17..21 入详情档、lan_net 三常量无锚标注、pitch=0.0f 向量、near 软浮点口径）。
- 小件：tick_exec.rs 拆分（独占写码、单独一批）；对局运行期验证（他机，须用户安排，且先裁本机 War3.exe 口径）；J6 像素对拍（他机）。

## 总验收

同模板「账目」骨架。RNG-SWAP-W 交实际 API／证据向量／行为边界＋真实 test／build 输出，并逐条列出换核后由偏差钉改正向的用例；取证窗（AIDRIVE-EV／REMAIN7-EV）交「可落码分支＋仍阻塞分支」＋执行台对拍记录＋双跑同哈希。总控核对 Pending 没被抹、共享文档没有回退他窗的行、台账无重号、`evidence_index_format` 绿。本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词，或控制器按用户 2026-12-03 令开出的窗口，才构成对应窗口的任务。
