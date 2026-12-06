# BOOLEXPR-3 任务记录（2026-12-06：E-0211 增补Z-2 C9／C10／C12 消费＋比较包装钉值——纯消费写码窗）

## 目标

纯消费写码窗（对局线），消费 `docs/evidence/e0211.md` 增补Z-2（Z-2§1／§2／§5、契约 C9／C10／C12、U-VE-2 定谳）及验收向量 `evidence/summaries/e0211-boolexpr-ev2-emu.txt`（F0–F8；预期值机械解析、不手抄）。范围四件：

- **(a) 空码叶（C9＝U2）**：`Condition(null)`／`Filter(null)` 建非空叶（产品结构面已符）；叶求值遇内层码空＝引擎调码体返 1 不写出参（残留面）——产品沿消费注记Z 有意偏差①计 0，不再结构化停、不调 VM。三拒点：`trigger_host.rs` LEAF_NULL_CODE／leaf_blocked（code==0 分支）、`boolexpr_eval.rs` CoreRealm::eval_leaf（code==0 早返）、`native/nested.rs` ArmRealm::leaf_request（`code==0 || !attended`）。
- **(b) 条件表活走查（C10＝U3）**：折算环＝活走查非快照四向（头插即入／删未访即跳／删自身·整表清即终止／无改表全走）——重点修「删自身」向（Vec remove(当前位) 后继前移被跳，与引擎不符）。
- **(c) 臂内 fire 槽面（C12）**：槽 3 三态（空槽→0／已压→值／未定→仍拒）；臂内 fire 不压不清；槽 6 分量（GetTriggerEventId＝id−0x80200）臂内目标窗接线；槽 4／5 核证；0x80274 对拍登记。
- **(d) 比较包装钉值**：比较核六 op／双 ε 对拍（相符零改）；CMP_INT 0x80106 早退恒真＋INT2F 位型三条钉。

不在本刀（登记不改）：C11 走查形（＝BOOLEXPR-4 另窗，待本窗收班后开）；F4 状态臂语义名；F7 写监视安装体/解释器切片；F8 槽8 转调；沿留①②④⑧。零 REA job、零 War3.exe 启动。

## 开工核对（2026-12-06）

- 派出时 HEAD `06dc832b`（任务书口径：台账末节 R115、EVIDENCE 末号 E-0336）；实开工时 HEAD 已前移——`python -I scripts/window_stage.py sentinel --fix` 后实测 HEAD `93328b11`（同日已落：M-TEXT-3 419061ad、菜单 R114 出包 1748120c、INPUT-EV3 6b62b54c＋06dc832b、FXENV-EV2 b33fd408＋f7dbb177、UANIM-3 6dc6d35c＋c24cc006、BOOLEXPR-EV2 30b0d8e1＋35ef78a9、JGAP-EV 9498a4de＋93328b11——JGAP-EV 占对局台账 **R116**，本窗台账按先落保号顺延为 **R117**）；工作树在途件（只读不碰）：MENU-EV3 的 `crates/war3/tests/common/native_ledger.rs`／`docs/evidence/e0262.md`／`e0310.md`／探针四件未入库，另有他窗在途 `crates/war3/tests/menu_lan_e0325.rs` 与 `docs/evidence/e0264/e0268/e0279/e0300/e0313.md` 等零触碰。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（在档一致）；本窗零 REA、零 War3.exe。
- 收班前再核 git log：无新增入库提交影响本窗文件面（收班对账见末节）。
- 本机工具链 rustc／cargo stable 1.99.1。

## 证据 ID 与依赖

| 证据 | 用途 |
|---|---|
| E-0211 增补Z-2（Z-2§1 解析核与空码叶、§2 条件表活走查、§5 槽面与比较核、C9/C10/C12、沿留与未决） | 权威契约 |
| `evidence/summaries/e0211-boolexpr-ev2-emu.txt` §F0/F1/F2/F3/F6（69 检） | 验收向量机械解析 |
| `evidence/parsers/probe_e0211_boolexpr_ev2_emu.py`（F3 表配置核对：remself 表 [a3,b3] 无后继） | 转录依据（可复跑不改） |
| E-0242（GameStateEvent 主链与文末收窄段、U-VE-2 INT2F） | 上游只引不重取 |
| E-0269（玩家事件、GetTriggerPlayer 字节直读补记七）、E-0263（fire 核压槽 3 形状 FUN_6f26b980）、E-0231（GetTriggerEventId=0x6f1e5d90 勘定、GetExpiredTimer 槽 5）、E-0327/E-0328 | 上游只引不重取 |
| 前任任务记录 `battle-boolexpr-consume-20261205.md`／`battle-boolexpr2-consume-20261205.md` | 落点与有意口径 |

被 Z-2 定谳推翻的旧读法（消费注记Z「U2 两读法叶值相反、不选边」／消费注记Z-2「U3 叶执行中表项被清空＝未定义面、产品循环止」／「臂内 fire 档 3–6 待证」）不作前提——档内原文不改，处置见 e0211.md 消费注记Z-3。

## 任务书前提核对（逐条对本仓核实）

1. **(a) F1.cache／seth／oldkeep**：产品 `Condition`/`Filter` 经 `register` 每调新建句柄、无按 code 缓存（`trigger_host.rs` 核对在案）——按任务书「未复用则只登记不实现」处置。
2. **(b) 三向现状**：头插（push 入表序尾＝走查序末）/删未访（活读顺延）/整表清（drain→读 None 止）产品原形与引擎同形——只补钉；删自身一向确与引擎不符（remove 后 index+=1 跳过一件）——本窗主修。
3. **(c) 0x80274**：产品 `dispatch_pre` 已有 `KEY_PENDING_DECREMENT` 分支（递减 clamp≥0 返 1 不点火）——与 F6.80274/80274b 对拍相符，只登记。
4. **(c) 槽 5**：读方 GetExpiredTimer（FUN_6f26b670(ctx,5)，E-0231 K）＋源值（timer fire 窗源句柄）在档且产品已接（runtime.rs `ctx_slot5` 窗置/清）——已接线面，对拍不改。
5. **(c) 槽 4**：产品无读方原生在档——登记不接（未猜）。
6. **(d) compare**：产品六 op／双 ε／越界→0 与 F6.cmpops/cmpfloat 向量逐条相符（含 0.002f32−0.001f32=ε1 精确差、≥ 含等）——**零改**，只补钉；CMP_INT 早退缺失＝`integer_write_hits` 一律 `compare(new as f32,…)`——补 `compare_int_wrapped`。
7. **(c) 域层六 fire 窗盘点**：emit_unit_death／emit_region_event／emit_unit_item／单位交互／建造完成／timer fire——death/region 压槽 3 形状在档〔E-0263〕值面未钉、其余四窗压栈面在档证据未及——全部标 Undetermined（原 None→拒行为保持）。

## 实现范围（已落码；依据逐处注在锚）

### (a) 空码叶

- `trigger_host.rs`：删 `LEAF_NULL_CODE` 拒因常量（死码）；`leaf_blocked` 撤 code==0 分支（单形 LEAF_NEEDS_VM，锚=FN_FILTER_EVAL）；`HostRealm::eval_leaf`／`TriggerHost` 直配 `eval_leaf` 的 code==0 → `Ok(LeafOutcome::InnerCodeEmpty)`（读数注入面对空码不记调用——引擎无调用）。模块文档「U2 沿留不选边＝结构化停」句改判。
- `boolexpr_eval.rs`：`CoreRealm::eval_leaf` 的 code==0 早返 `Err` 改 `Ok(InnerCodeEmpty)`（门序：J 空→对解析——空码判定先于可达性门，Z-2§1 F2.gate）。
- `nested.rs`：`ArmRealm::leaf_request` 的 `code==0 || !attended` 析出——code==0 → `Ok(Some(InnerCodeEmpty))`（即时结局、不挂起、无 VM 调用）；`ArmRealm::eval_leaf`（直写形防面）同口径。模块文档同步。
- `collections.rs`：`TickExecCore`（一次性判定面）`eval_leaf` code==0 → `Ok(InnerCodeEmpty)`——`Filter(null)` 枚举过滤全拒由此自然得出（「叶值非 0 才收」既有规则）。
- `boolexpr/mod.rs`：`LeafOutcome::InnerCodeEmpty` 注记补 Z-2§1 定谳引用（变体与 leaf_value 映射零变）。

### (b) 条件表活走查

- `boolexpr/mod.rs`：新 `CondRemoval{pos, clear}`；`TriggerRealm::take_cond_removals()` 缺省空（arena/测试 realm 零改）；`fold` 每迭代「窗前清残留→求值→折算→取删除事件判终止（本下标被删或整表清）」——折算先于终止判定（被删条件自身值计入已走累计）。
- `boolexpr/machine.rs`：`TriggerEvalMachine` Fold 阶段同判（step/resume 两 Done 站；机创建站前清残留）；`absorb` 并入两站（终止时以已走累计收口进 Aggregate）。
- `trigger_host.rs`：删除事件日志 `cond_removals: BTreeMap<trigger, Vec<CondRemoval>>`；`record_cond_removal`／`take_trigger_cond_removals`（pub——测试/宿主面）；`remove_trigger_condition`（首个同内层项＋删除位入日志）／`clear_trigger_conditions`（整表清事件）两半体方法；`HostRealm` trait 方法委派。
- `player_trig_geom_natives/trigger_coroutine.rs`：TriggerRemoveCondition／TriggerClearConditions 改经宿主半体（删除语义零变：首个同内层项／destroyed_boolexprs 登记／包装表 retain 零变；新增删除事件记录）。
- `boolexpr_eval.rs`／`nested.rs`：CoreRealm／ArmRealm 实现 `take_cond_removals`（按 realm 绑定触发器取）。

### (c) 臂内 fire 槽面

- `tick_exec.rs`：`CtxSlot3{Empty, Pushed(i32), Undetermined}` 三态（缺省 Empty；`resolved()` 辅助——Empty→None/Pushed→Some）；字段 `ctx_slot3` 换型；文档引 Z-2§5/F6。
- `event_context.rs`：GetTriggerPlayer 三态——Empty→`handle_slot(0)`（F6.gettp2）、Pushed→`handle_slot(v)`（F6.gettp）、Undetermined→结构化拒（拒因「来源未定——禁静默 0」，锚 0x6f1e5df0）。
- `player.rs`：GetWinningPlayer 同策——Undetermined→拒（红线）、Empty/Pushed 经 `resolved()` 进 `get_winning_player`（既有门 ==0x80200 零变）。
- `tick_exec/state.rs`：`set_ctx_slot3` 注入面 → Pushed（语义/签名不变——两既有测试注入零改）。
- `nested.rs` FireFrame：目标窗（cur 元组扩 `saved_key`）入窗置 `ctx_event_key = Some(key)`（槽 6 分量——分发站四压之 {6,键−0x80200}；GetTriggerEventId=槽 6 读 0x6f1e5d90〔E-0231 勘定〕、五键门 native 同读）、收口复原；ignite/abandon 路径随 close 复原（嵌套 LIFO 不越窗）。模块文档同步（臂内 fire 不压不清槽 3）。
- `tick_exec/events.rs` 五窗（death/region/item/interaction/construct）＋`tick_exec/runtime.rs` timer 窗：窗内置 `CtxSlot3::Undetermined`、收口复原（原 None→拒行为保持——显式化，红线不静默 0）。
- 臂内 fire 两站（players.rs RemovePlayer／game_state.rs SetIntegerGameState）：零改动即满足「不压不清」（续体帧本就不触槽 3）。

### (d) 比较包装

- `variable_events.rs`：`compare` 零改（对拍相符——注记补 F0.jt/F6.cmpops/cmpfloat 引用）；新增 `compare_int_wrapped(op_key, new, limit)`——op==0x80106 早退恒真（F6.cmpint2）、其余 `compare(op_key, new as f32, limit)`（INT2F 在包装内——F6.cmpint；大数舍入未取证不加断言、不另写转换体）；`GameStateEventRegistry::integer_write_hits` 改经包装。

### 测试面

- 新子模块三件（根文件 `#[path]` 挂载）：`walk.rs` 8 测（F3.add/rem/remself/clear/stable 五向量钉＋删自身有后继契约推导变体〔测试名与断言标明「非向量」〕＋续体机同判＋臂内 fire 删自身 e2e〔真 JASS 条件函数 TriggerRemoveCondition(gt,tc_b) 删自身→cc 零调、动作仍执行〕）；`ctxslot.rs` 5 测（臂内 fire 空槽 GetTriggerPlayer=0＋GetTriggerEventId=0xd／外层 set_ctx_slot3 沿读／纯上下文 GetTriggerPlayer=0／死亡窗 Undetermined 拒〔emit_unit_death e2e——条件中止、不点火、不静默 0〕／GetWinningPlayer 三态 Empty·Pushed）；`cmpint.rs` 7 测（六 op 向量＋0x80100→0／EQ 严格边界／NE 含等边界〔0.002f32−0.001f32=ε1 精确〕／CMP_INT 转换后比较／0x80106 早退恒真／INT2F 位型三条／integer_write_hits 路由〔NE 恒命中＋保序〕）。
- 旧锚改注（逐处注明依据）：`product.rs` `c2_host_level_leaf_is_structured_stop` 宿主层空码段（改判计 0 非停——Z-2§1 F2/C9）；`nested.rs` 两测更名改锚（`in_arm_null_code_leaf_counts_zero_window_clean`／`in_arm_fire_null_code_condition_counts_zero_not_blocked`——EvalBlocked 锚作废）；`jass_enum_rng_e0269.rs` `event_source_reader_trio`（GetTriggerPlayer 空槽=0——F6.gettp2）。
- 源码与注释「U2 沿留／不选边／FUN_6f266f90 体未取」各句同步改判（trigger_host.rs／boolexpr_eval.rs／nested.rs／boolexpr/mod.rs／根测试文件头）。

## 有意口径与披露

1. 「删自身有后继」变体＝**契约文本推导、非向量**（F3.remself 的表 [a3,b3] 无后继——探针 F3 节核对在案；引擎侧依据＝C10「删自身即沿 +4 读空终止」＋F3.rem 伴生面「节点三清」）；测试名 `remself_with_successor_terminates_derived_not_vector` 标明。
2. 域层六 fire 窗标 Undetermined＝行为保持（原 None→拒），非行为改判；region/timer 窗不置 `ctx_event_key`＝`GetTriggerEventId` 在区域/定时器事件条件返 0（既有面，登记沿留——接线归各事件域窗）。
3. 文件面外必要改动（如实披露）：`tick_exec/state.rs`（set_ctx_slot3 换型）、`tick_exec/events.rs`＋`runtime.rs`（六窗标记——(c) 确需）、`collections.rs`（空码口径）、`player_trig_geom_natives/{player,trigger_coroutine}.rs`（任务书点名面）；`tests/jass_enum_rng_e0269.rs`（旧锚改注——任务书点名套件之一）。
4. 审计投影预期：`native_coverage_audit` 空参探针 GetTriggerPlayer 由 ArmedReject→ArmedOk（拒因直方图「ctx 槽 3 缺席」行消失）——任务书「两表应一致」预期对这一行不成立＝②项改判的审计面投影（终态读数见下）。

## 验证结果

### 主树迭代（多窗在途，读数仅作迭代参考）

- `cargo test -p war3 --test battle_boolexpr_e0211`：**67/67**（47 旧测含 3 改锚＋20 新测）。
- 邻域与间接引用套件主树预跑全绿（ evtctx 30／tick_runtime 19／death_source 11／jass_tick_exec 18／jass_trigger 5／trigger_journal 14／battle_state 19／combat_rules 18／jass_stream 5／jass_runtime(域) 7／jass_vm_exec 19／receive_damage 11／battle_misc_ui_flow 30／bridge 13／item 40／doodad_audio 4／unit_attrs 7／player_result 6／world_entry 8／melee 四套 3/4/11/1／jass_e0211 7／jass_compiler 39／game_client_script 8／camera_state 4／camstate 19／entity_model_binding 24／entity_render 15／world_scene 5/5/2／replay_playback 9／save_write_orch 10／netcmd_pump 8／game_host_chain 5／prod_attack 4／unit_anim 19／unit_anim_events 16／fmod 9／quest_board 13 等逐套 0 败）。
- rustfmt 单文件（--edition 2021）触及件全过；`cargo check -p war3 --lib` EXIT=0（触及面零新增告警；attack_chain 四条 unused doc comment＝HEAD 既存）。

### 隔离树定谳（`git archive 93328b11`＋本窗文件、独立 target `E:/…/.local/boolexpr3-20261206/target`、testdata Junction；全量未跑——2026-12-05 用户令多窗口开发不跑全量）

- **基线（纯 HEAD）**：审计 `--test-threads=1` 15/15，全表 1291＝ArmedOk **1157**／ArmedReject **134**、`common.j` 1160＝**1108/52**、拒因直方图含「ctx 槽 3 缺席」×1——与 GATE-V 在档口径同值（记录见 baseline-audit2.log）。
- **终态（本窗文件叠置）**：
  - 定向套件 **48 个二进制全过、EXIT=0**（final-suites.log；任务书「至少含」14 套全取：battle_boolexpr_e0211／variable_events_e0242／trigger_events_e0211／jass_tick_exec_e0211_e0231／jass_trigger_e0211／trigger_journal_e0211_e0231／battle_state_e0211_e0231／combat_rules_e0211_e0231／jass_stream_e0211／jass_runtime_e0211／jass_vm_exec_e0211／battle_player_trig_geom_e0327／jass_enum_rng_e0269／native_coverage_audit_e0211〔另跑见下〕；另有触及文件域与 `tests/common` 间接引用 VM 核 34 套，逐套读数见 final-suites.log）。
  - 审计终态（final-audit.log）：15/15；全表 ArmedOk **1158**／ArmedReject **133**、`common.j` **1109/51**；拒因直方图与基线逐行比对恰一行不同＝「ctx 槽 3 缺席」消失（预期投影，见有意口径 4）；族表逐行相同。
  - melee 停点表（只设 `STOPMAP_OUT`）：四车道 stops.tsv／stopmap_aggregate.tsv／journal_*／kinds／pre_run／anomalies／static_register 对基线**全同哈希**；frames.tsv 四车道仅 `wall_us` 计时列漂移（内容列逐帧相同）——零新增停点。
  - `cargo check -p war3 --all-targets`（final-check.log）：EXIT=0。
  - evidence_index_format（共享文档 blob 置入后）：5/5 EXIT=0。

### 过程事故（自纠，如实入记录）

1. **隔离树陈旧 rlib 假读数**：首次基线构建被坏路径 target 变量（反斜杠被 shell 吃掉）打断、二跑同 target 复用半成品——外置探针测试对 `GetTriggerPlayer` 读到 `Ok`（假），与臂码 `None→Err` 矛盾；逐臂排除后以 lib 内 cfg(test) 探针定谳臂行为正确，整树＋target 删除重建后基线复跑即与 GATE-V 口径同值（1157/134＋「ctx 槽 3 缺席」拒行在案）。教训＝基线数必须出干净 target 的首轮构建（isolated-tree-verify-traps 坑 2 同族）。
2. `walk.rs` 首版两处测试自身错（触发器句柄未建即挂条件、F3.add 的 d 叶误先入表被走两次）——首跑 8 红自纠后全绿；非产品码错。

## 未决与沿留（移交）

- **C11 走查形**＝BOOLEXPR-4 窗（组快照＋活门/力核活过滤/ForForce 活掩码/ForceEnumPlayers 门序）——本窗按任务书避 nested.rs 撞面未触，待本窗收班后开。
- F1.cache/seth/oldkeep＝已取证未消费（产品无按 code 缓存，登记）。
- 槽 4（源格）读方/源值、region/timer 窗槽 6 分量、death/item 等 fire 核槽 3 值面——登记不猜（详见 e0211.md 消费注记Z-3 沿留节）。
- 串线写监视整线（U-VE-3）不动。

## 账目

- `docs/evidence/e0211.md` 文末追加「消费注记Z-3（BOOLEXPR-3）」（HEAD blob 重建、纯 LF 追加）。
- 对局台账 `.zcode/plans/battle-parity-ledger.md` 追加 **R118** 节（开工时末节 R116＝JGAP-EV、班中 R117 被 HUD-EV3 占用——先落保号顺延；HEAD blob 重建 PATH=BLOBFILE）。
- `docs/TRACKS.md` 三处：TR-BATTLE 挂号行句首⓪／台账末节索引对局行 R117／前沿与下一入口行句首⓪（HEAD blob 重建 PATH=BLOBFILE）。
- `docs/EVIDENCE.md` E-0211 行开发列追加一段 token（HEAD blob 重建 PATH=BLOBFILE；索引行字数纪律）。
- 提交：代码与测试走盘面路径（window_stage 圈定本窗文件）；共享四文档 PATH=BLOBFILE；本任务记录单文件工作树路径提交。
- 收尾清理：`.local/boolexpr3-20261206/`（隔离树 testdata Junction 先摘、零重解析点核 0 后 rm；驱动脚本与日志不入仓）。

## 收班对账（提交前）

- git log 再核＋AGENTS.md 用户令段重读：提交时 HEAD `45d5df36`（班中他窗落库七笔——HUD-EV3 四笔〔996be9e1/447923f6/101859f6/73f98fc9〕占对局台账 R117、SPLAT-EV 两笔、LMCREATE-W 两笔〔7b4d7cf8/45d5df36，菜单线 crates 码＋菜单台账 R115〕——本窗按先落保号顺延为 **R118**；七笔与本窗 17 个 crates/tests 文件面零交集〔逐笔 diff --name-only 核对在案〕；主树并集编译核 `cargo check -p war3 --lib` 零错）；无影响本窗文件面的新令；多窗口令（2026-12-05）有效——全量未跑。
- 共享文档提交走 HEAD＋仅本窗增量 blob，盘面他窗在途件（MENU-EV3 的 native_ledger.rs/e0262/e0310、menu_lan_e0325.rs、e0264/e0268/e0279/e0300/e0313.md）只读不碰、不卷入。

## 账目补丁（编排窗核账转来，2026-12-06）

- 核 7e8a3842 三处与事实不符，纯文档一笔修正（PATH=BLOBFILE、基=fa182115、零 crates/）：① EVIDENCE E-0211 行开发列 token 轮号笔误「增补Z-2 消费=C9·C10·C12 落码（R117）」→**（R118）**（R117=HUD-EV3；台账节/提交消息均 R118）；② TRACKS 两处「零 crates/」与本窗事实相反（本窗改 14 个 crates/ 源码＋7 个 tests 文件）——核账单点名的 TR-BATTLE 挂号行 R118 段末与台账末节索引对局行 R118 句末，改「零 REA job、零新 E-ID、零 War3.exe 启动/attach」（同台账 R118 节原形）；③ 同病第三处一并同笔修正并披露＝前沿行 R118 段「零 job 零 War3.exe 零 crates/」同形改写。evidence_index_format 隔离树（git archive fa182115＋两 blob 置入、独立 target、testdata Junction）实绩见 patch-eif.log。本补丁提交号见提交消息与收班回执。
