# BOOLEXPR-W 任务记录（2026-12-05：E-0211 增补Z 落码契约 C1–C8 消费——boolexpr 对象模型／求值／折算环／聚合器／入口衔接／枚举过滤／kind 来源）

## 目标

纯消费写码窗（对局线）：消费 `docs/evidence/e0211.md` 文末「增补Z」落码契约 C1–C8，解除产品「条件在档＝结构化停」的可解除部分与 `collections.rs` 四处非空 filter 拒面；落产品侧勘误候选 13–17。零 REA job、零 War3.exe 启动、零新 E-ID。

## 开工核对（2026-12-05）

- `python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`；`git fetch` 后 `HEAD = origin/main = 4b94aef2`；工作树净（仅派工档 `.zcode/plans/parallel-development-prompts-20261205.md` 未入库）。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（在档一致）；`War3.exe` `487622df…e5e0f2`（在档一致）。
- 台账末节＝对局台账 R98（UANIM-EV）；R97「下一刀」＝本窗，未被动过。`docs/evidence/e0211.md` 最近提交 `6901c9f6`（增补Z 本体），文末尚无消费注记；`e0239.md` 同。
- 两摘要 LF 归一 sha256 与在档一致：`e0211-boolexpr-static.txt` `5279db70…fdd27`（51266 B）、`e0211-boolexpr-emu.txt` `b211ba2d…35f66f`（19938 B）。
- 本机工具链：rustc 1.99.1 / cargo 1.99.1（stable）。

## 证据 ID 与依赖

| 证据 | 用途 |
|---|---|
| E-0211 增补Z（Z1–Z9、C1–C8、验收向量表、勘误候选 1–17、沿留①–⑧） | 权威契约 |
| E-0239 文末「未决①–④闭合与勘误候选」 | 借出链／生成器槽0＝创建体；本窗追加消费注记 |
| `evidence/summaries/e0211-boolexpr-static.txt` §1–§11 | 六类 vt／求值体逐句／折算环·聚合器逐句／槽 API／枚举回调 |
| `evidence/summaries/e0211-boolexpr-emu.txt` §E0–§E10 | 验收向量（测试预期值机械解析） |
| 上游只引不重取 | 增补M／P／S／w25、E-0269 §2–§5、E-0245 §5/§7、E-0242、E-0327 ③（`Enable/DisableTrigger` 读写 `+0x64` 统计对象） |

## 重入协议判定（任务书红线：「先查在库重入协议…是否足以承载『压槽→调 VM→状态码==1 取出参原值』；不足则登记未决，不自造协议」）

在库通道逐条核：

1. **`stream_vm::NativeBridge::take_reentrant_calls`**（`stream_vm.rs` 0x15 收尾①，`stream_vm.rs:1332–1361`）：VM 在 native **返回之后**取走进入字、逐个压边界帧跑完，`VmExit.return_value` **丢弃**，无请求／应答关联。三条硬缺口——①时序（native 已返回，槽 0 已写定）②无返回值回传通道③一次性批量。**不足以承载**条件叶「调 VM→状态码 1→取出参原值」。
2. **子线程通道 `next_spawned_thread`／`record_spawned_exit`**（0x15 收尾②）：只回抛退出码与可续跑状态，无返回值，且同在 native 返回后。**不足**。
3. **域层（VM 之外）`TickExecDomain::run_entry`**（`tick_exec/runtime.rs:373`；fire 通路动作环 `drain_action_entries` 同款）：在无 VM 运行在场时以会话域（全局表／串堆／桥）压边界帧跑单个进入字，返回 `Result<VmExit{code, return_value}, VmError>`——**形状恰为「压槽→调 VM→状态码==1(`EXIT_COMPLETED`)→取出参原值」**。事件 fire 路径（`on_game_tick` 族1 fire、`emit_*` 各发射面）在域层调用分发站，无 VM 在场——**该侧在库机制足以承载**，本窗接线；这不是新协议（与动作环同一函数）。
4. **native 臂内**（JASS 调 `TriggerEvaluate`／`GroupEnumUnits*` 带 filter／`ForceEnumPlayers` 带 filter；native 臂内 fire 两站＝`native/players.rs` RemovePlayer、`variable_events.rs` 写监视）：桥是 VM 的被调方，`runtime.rs:171` 在库注记「native 臂内不可重入第二个 VM」。**不足**——保持结构化拒，拒因改写为精确未接项（见下「未决 U1」），不自造协议。

结论：**VM 外 fire 路径＝真求值接线；native 臂内路径＝结构化拒＋未决登记**。

## 跨证据对读（不改证，只记产品建模口径）

- `[trg+0x64]`（IntMini#2）：Z7/Z8＝fire 门 kind、值＝域对象表项 1 的 `[+0x78]`；E-0327 ③＝`EnableTrigger`（`push 1`）／`DisableTrigger`（`push 0`）／`IsTriggerEnabled` 读写的统计对象。二者同一单元——**fire 门 kind 即触发器使能统计值**，逐触发器（natives 逐触发器写）。产品保留 E-0327 落码的逐触发器 `gate_kind_064` 承载（不改其行为），初值取类型级 kind 源。
- `[trg+0x48]`（IntMini#1）：折算／聚合 kind，证据集内无写方（Z8 两通道）→ 类型级单点、活读。实值运行期未取，沿用建模锚「零条件＝AND 折算＝真」。
- E-0327 摘要 `B1.1 IsTriggerEnabled init==1` 的初值 1 是探针夹具（`probe_e0327_…_emu.py:361` 手写 `trig+0x64+8=1`），不是引擎初值证据——产品不据此改初值。
- Z8 写方扫描（地址带 0x6f277000–0x6f27d000）未覆盖 `EnableTrigger`／`DisableTrigger` 原生体（0x6f1e0010／0x6f1dfc50）对 `+0x64` 单元的统计值写——该两体是值写（经解析对象的 `[+0x78]`），非 {句柄,标签} 对写；与 Z8「对写仅构造器＋挂接链」不冲突。

## 实现范围

- 新模块 `crates/war3/src/world_runtime/boolexpr/`：`mod.rs`（`ExprNode`〔C1〕、`eval_expr`〔C2/C3〕、`fold`〔C4〕、`aggregate_table`／`aggregate`〔C5〕、`evaluate`／`execute`／`fire`〔C6〕、`TriggerKindSource`〔C8〕、`ExprRealm`／`TriggerRealm` 两 trait）、`va.rs`（证据锚）、`slot.rs`（过滤槽号）、`group_enum.rs`（组枚举回调门序，C7）；`world_runtime.rs` 仅 `pub mod boolexpr;` 接线。
- `script_runtime/trigger_host.rs`：整档改写——对象模型（子式槽置空、tcnd 包装恒建且不可再入式、`Filter` 同建叶）、`TriggerEvaluate`／`TriggerExecute` 计数（C6）、类型级 kind 源（C8，移除逐触发器 `set_eval_kinds`）、模头与字段注记勘误 13–17。
- `script_runtime/trigger_events.rs`＋新 `trigger_events/dispatch.rs`：分发站／点火体泛化到 realm；fire 门序按 C6。
- `script_runtime/tick_exec/`：新子模块 `boolexpr_eval.rs` 承载域层条件叶同步调码（`run_core_entry` 同款）＋槽 2 窗口＋条件叶执行 journal（`TriggerJournalOp::ConditionRun`）。**任务书文件面外的必要接线（如实披露）**：`tick_exec/events.rs`（五处 fire 站统一经 `TickExecDomain::fire_trigger`）、`tick_exec/runtime.rs`（`run_core_entry` 抽出与动作环共用；`globals`／`strings` 可见性 `pub(super)`）、`tick_exec/journal.rs`（`ConditionRun` 步、`SetKindSource`／`SetGateStat` 回放臂）、`tick_exec.rs`（`mod boolexpr_eval;`）。任务书所列 `native.rs` 零触碰。
- `script_runtime/tick_exec/native/collections.rs`：四处 filter 站按 C7 改写。
- `script_runtime/variable_events.rs`：一处文档注记（kind 源口径），无行为改动。
- 测试：新 `crates/war3/tests/battle_boolexpr_e0211.rs`＋`tests/battle_boolexpr_e0211/{vec,domain,jass,product}.rs`；被证据推翻的旧锚逐处改注（`trigger_events_e0211`、`melee_armed_e0269`、`world_entry_script_e0231`、`jass_tick_exec_e0211_e0231`、`jass_trigger_e0211`、`trigger_journal_e0211_e0231`、`jass_enum_rng_e0269`、`stopmap/{select,synthetic}.rs`、`death_source_e0263`）。
- 文档：`docs/evidence/e0211.md` 文末消费注记Z、`docs/evidence/e0239.md` 文末消费注记、`docs/EVIDENCE.md` E-0211／E-0239 两行开发列、`docs/TRACKS.md` TR-BATTLE 三处（节内已落码行、轨道总览行、台账末节索引行）、`docs/matrix.md` E-0239 行状态格、对局台账 `.zcode/plans/battle-parity-ledger.md` R99、本记录。
- 红线自查修正一处：初稿 `TriggerKindSource::MODEL_ANCHOR` 把 fire 门初值写成 1（E9 配方 `trigger(kind, gate=1)` 的「任意非零门」），与 C8 来源探针 E10 的标定向量「表项 0/1＝2/2」及旧产品 CreateTrigger 初值 2/2 不一致——改回 2（产品只判 `!= 0`，行为等价；缺省值不偏离配方向量与既有初值）。

## 未决与未接项（登记，不猜）

- **U1（任务书红线下登记）native 臂内同步嵌套 VM 调用**：需「桥在 `try_call` 内请求 VM 同步跑一个进入字并取回 `{状态码, 出参原值}`」。影响面＝JASS 调 `TriggerEvaluate(t)` 且条件含叶（`blizzard.j` `ConditionalTriggerExecute` 带条件触发器）、`GroupEnumUnitsInRange`／`InRangeOfLoc`／`OfPlayer`／`ForceEnumPlayers` 的叶过滤式、native 臂内 fire 两站。证据侧对应＝`FUN_6f1da9a0`（调码体）→`FUN_6f1bfac0`（`[a1]=0` 先清出参→`0x6f7e2fa0`→EAX 状态码）。产品保持结构化拒。
- **U2 `Condition(null)`／`Filter(null)`**：`FUN_6f266f90(null)` 体＝增补Z 沿留⑤，返回「空码实例」还是空句柄未证——两种读法叶值相反（门①真 vs 包装内层空计假）。产品对该叶评估＝结构化停（不选边）。
- **U3 条件函数执行期对同一触发器条件表的增删**：引擎折算环沿链活走（Z3 步 4 `node=[node+4]`）；产品条件链游标同取活走，但表项在叶执行中被清空时的引擎行为＝未定义面，产品＝循环止。
- **U4 `TriggerExecute` 动作的 ctx 槽 2 窗口**：在库重入协议无「排空完成」回调，桥无法界定槽 2 作用域——`TriggerExecute` 动作内 `GetTriggeringTrigger` 仍读不到触发器（沿留，归 U1 同一协议面）。
- **U5 其余 filter 站**（非本窗文件面）：`GroupEnumUnitsSelected`（`misc_ui_flow_natives`）、`GroupEnumUnitsOfType`／`InRect`、`*Counted` 族（`unit_attrs_natives`）、`EnumItemsInRect`（`item_natives`）、`EnumDestructablesInRect`（`doodad_audio_natives`）、`ForceEnumAllies`／`Enemies`——各自拒面未动，同受 U1 约束。
- 沿留①–⑧只引用：①装表站／表项实值 ②q 缓存粒度 ③`FUN_6f1bfac0` 状态码语义 ④别类 `[reg+0x78]` 43 站 ⑤`FUN_6f266f90` 内部 ⑥槽8 转调体 ⑦`TriggerClearConditions`／`TriggerRemoveCondition` 体 ⑧内建触发器挂接链。

## 验证结果（最终文件态；隔离树＝`git archive 4b94aef2`＋本窗文件，`.local/boolexpr-w/`）

口径：**全量未跑（多窗口令，2026-12-05）**——任务书「正式数走隔离树全量」一项按用户令不再执行，以下为定向套件实际输出（日志在 `.local/boolexpr-w/`）。

- 新套件：`cargo test -p war3 --test battle_boolexpr_e0211` → `test result: ok. 21 passed; 0 failed`。先红→转绿经过：编译错两轮（库 6／测试 14）、地址常量命名混用一轮（原生体 0x6f1f9xxx 与方法体 0x6f279xxx 分列）、E0428 一轮；向量抓出产品转录错一处（组枚举回调「释放引用」须在单位引用派生成功分支内，E7）、测试 arena 建模错两处（`Cond::NoWrapper`＝链尾误读、E4b 轨迹累加）；同域回归三红皆旧锚（`dispatch_station_gates_and_fire` 我方读数通道门关极性、`initbase_four_family_containers` 非空 filter 必拒、`booty_bay_corpus_lane_smoke` TriggerExecute 两计数）。
- 同域定向回归（`cargo test -p war3 --no-fail-fast --test …`，20 个二进制）：**210 项全过、EXIT=0**（`r4.log`）——`battle_boolexpr_e0211` 21、`jass_tick_exec_e0211_e0231` 18、`battle_state_e0211_e0231` 13、`battle_player_trig_geom_e0327` 6、`trigger_events_e0211` 11、`trigger_journal_e0211_e0231` 6、`jass_trigger_e0211` 5、`melee_stopmap_e0269` 4、`melee_armed_e0269` 3、`melee_e0278` 11、`melee_parity_e2e_b8` 4、`melee_closure_audit_e0269` 1、`world_entry_script_e0231` 8、`jass_enum_rng_e0269` 19、`death_source_e0263` 6、`variable_events_e0242` 4、`battle_item_e0309` 40、`battle_misc_ui_flow_e0328_bridge` 11、`evidence_index_format` 5、`native_coverage_audit_e0211` 15。
- `cargo check --workspace --all-targets` EXIT=0（`chk1.log`）；终态 `cargo check -p war3 --all-targets` EXIT=0（`chk2.log`），本窗文件零新增告警（未用变量 `triggers`／`t`／`outer` 三条 HEAD 基线即在，基线另有 `t2` 一条已随改注消失——`base-chk.log` 对拍）。
- native 覆盖审计前后差**零**（HEAD 基线树 vs 终态，`--test-threads=1` 落盘）：全表 1291＝ArmedOk 1157／ArmedReject 134；`common.j` 面 1160＝1108／52；族表 29／28 行、拒因直方图 22／21 行逐行相同（`base-audit.log`／`audit-after2.log`／`audit-diff2.txt`）。审计按武装口径计，本刀改变的是求值行为。
- melee 停点表（`melee_stopmap_e0269` 短窗 200 帧×四车道，`STOPMAP_OUT` 落盘）：四跑停点行 0／16／0／16（D-NOTE=16），各车道 `stops.tsv` 与 `stopmap_aggregate.tsv` 对 HEAD 基线 sha256 相同（`stopmap-base/` vs `stopmap-after2/`）——无新增停点、无需重嵌。r4.sh 首跑误设 `STOPMAP_FRAMES=200` 触发长跑门断言「须大于短窗 200」＝脚本参数错（非产品回归），按基线参数重跑 4/4。
- 索引行回归 `evidence_index_format`（隔离树，EVIDENCE.md＝HEAD `02ddab12`＋本窗两行）：`test result: ok. 5 passed; 0 failed`；同轮 `battle_boolexpr_e0211` 21/21（`docgate.log`，消费注记追加后复跑）；其后仅一处断言行按 rustfmt 折行，复跑 `battle_boolexpr_e0211` 21/21、EXIT=0（`r5.log`）。本窗新文件与改写文件 `rustfmt --check`（逐文件，edition 2021）零差异。
- 行尾：本窗触及的既有文件盘面全为纯 CRLF（HEAD blob LF，入库由 `window_stage.py` 归一；EVIDENCE.md／TRACKS.md 为 HEAD 即有的混合形，走「HEAD＋仅本窗增量」blob）；新文件纯 LF。
- 未做：全量 `./war3rs.ps1 test`／`build`、`cargo test --workspace`（多窗口令）；他机运行期验证与 kind 实值探针（本机禁启动 War3.exe）。
