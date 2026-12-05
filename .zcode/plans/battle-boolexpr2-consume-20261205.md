# BOOLEXPR-2 任务记录（2026-12-05：E-0211 增补Z 未接项消费——A 段 U5 filter 站扩面＋B 段 U1／U4 native 臂内同步嵌套 VM 调用通道）

## 目标

纯消费写码窗（对局线），承接 R99（提交 `f6e41eac`）登记的未接项：

- **A 段＝U5**：其余带 filter 的枚举 native 按 `docs/evidence/e0211.md` 增补Z C7／Z6 改写——「非空即拒」→空过滤式（null／不可达／非 `bExp` 族）全过；含叶→结构化拒（拒因 `LEAF_NEEDS_VM`）。可单独成刀先提交。
- **B 段＝U1／U4**：native 臂内同步嵌套 VM 调用通道——JASS 调 `TriggerEvaluate` 带叶条件、枚举站含叶过滤式、native 臂内 fire 两站（`native/players.rs` RemovePlayer、`variable_events.rs` 写监视）；`TriggerExecute` 动作的 ctx 槽 2 窗口。方案先行（见「B 段方案」节）再落码。

U2（`Condition(null)`／`Filter(null)`）与 U3（条件表执行期增删）不动——前者是证据洞（增补Z 沿留⑤），后者是原版未定义面。零 REA job、零 War3.exe 启动、零新 E-ID。

## 开工核对（2026-12-05）

- `python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`；`git fetch` 后 `HEAD = d09058b6`、`origin/main = 4b94aef2`（本地领先三笔：`02ddab12`／`f6e41eac`／`d09058b6`，均为已入库提交，非在途改动）；工作树净（仅派工档 `.zcode/plans/parallel-development-prompts-20261205{,b}.md` 与 UANIM-W 任务记录 `.zcode/plans/battle-unit-anim-consume-20261205.md` 未入库）。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（在档一致）；`War3.exe` `487622df…e5e0f2`（在档一致）。
- 台账末节＝对局台账 R99（BOOLEXPR-W）；R99「未决与未接项」U1–U5 即本窗任务。`docs/evidence/e0211.md` 文末＝消费注记Z（提交 `f6e41eac`），其后无新增补。
- 两摘要 LF 归一 sha256 与在档一致（套件 `evidence_pins_and_anchor_addresses` 锁，本窗不动）。
- 本机工具链：rustc／cargo stable 1.99.1。

## 证据 ID 与依赖

| 证据 | 用途 |
|---|---|
| E-0211 增补Z（Z5 调码与门序、Z6 过滤上下文与槽号、Z7 入口衔接、C2／C3／C6／C7、消费注记Z 的 U1–U5） | 权威契约 |
| E-0309 增补五 事实四／契约 I23 | `EnumItemsInRect` 回调核 0x6f1e98b0 逐句（压槽 0xe→filter→过则有动作压槽 0xd→调→弹→弹 0xe） |
| E-0324 ② 矩形枚举／契约 D2 | `EnumDestructablesInRect`（0x6f1e0140→0x6f02f3f0 cb=0x6f1df8d0）槽 9／槽 12 压弹 |
| E-0328 Q2（外壳三步＋核 0x6f211290 逐句）／M7 | `ForceEnumAllies`／`ForceEnumEnemies`：清掩码→槽 `0..11` 升序→槽状态门→压槽 8→filter→弹→联盟判定→置位计数 |
| E-0327 ②（`ForceEnumPlayersCounted` A9.1–A9.3） | 核 `0x6f211290`：12 槽上界＋独立计数＋无符号比较 |
| E-0318 Q6（`*Counted` 终端 0x6f2162f0）／E-0269 §5 | 组枚举逐单位回调门序 |
| `evidence/summaries/e0211-boolexpr-{static,emu}.txt`、`e0211-natives.txt`（E-0253） | 拒锚（原生体地址）与验收向量机械解析 |

沿留①–⑧只引用不取值；kind 实值不写。

## 任务书前提核对（逐条对本仓核实）

1. **前提不符（A 段）**：`item_natives.rs` `EnumItemsInRect` 与 `doodad_audio_natives.rs` `EnumDestructablesInRect` **现并非「非空即拒」**——两站把 filter 原样存入 `enum_plans` 计划（`ItemEnumPlan`／`EnumDestructablesPlan`）后返回 Ok，全库无排空方（动作从不执行、计划只增）。处置：A 段只在「引擎会实际调 filter」的位置（rect 门后、快照非空）加含叶结构化拒（零副作用、不登记计划）；空过滤式照常登记。计划无人排空是既有状态，B 段以臂内同步执行闭合（见 B 段方案）。
2. **任务书十站未列、同体必改**：`q5_q6.rs` `GroupEnumUnitsInRangeOfLocCounted`（:372）与 `GroupEnumUnitsInRangeCounted` 共用 `enum_units_in_range_counted`→`apply_counted_enum`。
3. **任务书十站与五文件之外、同属 U5 类**：`player_trig_geom_natives/player.rs` `ForceEnumPlayersCounted`（:204）现 `filter != 0 即拒`；R99 U5 原文「`*Counted` 族」含之。本窗一并改写（**文件面外，如实披露**；该目录无他窗在途）。
4. **文件面外必要改动（如实披露）**：(a) 共享助手落点 `tick_exec/native/collections.rs`（`filter_verdict_in_arm`——R99 `eval_filter_in_arm` 的无锚形，五文件共用；B 段文件面内）；(b) 旧拒因常量随之成为死码须删：`misc_ui_flow_natives/mod.rs` `FILTER_UNEVIDENCED`、`unit_attrs_natives/mod.rs` `FILTER_UNSUPPORTED`（**目录声明文件——按「确需改动先披露」只删该常量与一行注释，声明区零改**）、`player_trig_geom_natives.rs` `FILTER_UNSUPPORTED`；(c) 被证据推翻的旧锚改注的测试文件见「实现范围」。

## A 段实现范围（已落码）

判定口径（各站一致，`tick_exec/native/collections.rs` 共享助手 `filter_verdict_in_arm`）：句柄经 is-a `bExp` 门——null／不可达／非 `bExp` 族＝**置空**（`None`＝无过滤＝全过）；可解析树经 `boolexpr::eval_expr` 精确求值（无叶树如 `And(null,null)`＝假）；**含叶**＝`EvalBlocked{LEAF_NEEDS_VM}`→结构化拒、零副作用（未接项 U1 的无 VM 面——B 段接通臂内续体后改走同步执行）。外壳语义零改：句柄解析失败早退、清掩码／清组顺序、journal 行、计划登记各按其在档证据。

| 站（原生体） | 落点 | 假过滤式的落法 |
|---|---|---|
| `GroupEnumUnitsSelected`（0x6f1e6bf0） | `misc_ui_flow_natives/select.rs` | 组重建为空 |
| `ForceEnumAllies`／`ForceEnumEnemies`（0x6f1e0d10／0x6f1e0d50） | `misc_ui_flow_natives/world_aux.rs` `force_enum` 外壳第 3 步 | 掩码 0／计数 0（清掩码先行不变） |
| `GroupEnumUnitsInRect`（0x6f1e6a50）／`GroupEnumUnitsOfType`（0x6f1e6b50） | `unit_attrs_natives/q5_q6.rs` | 组重建为空（journal `GroupEnumBoundary` 照落） |
| `GroupEnumUnitsInRectCounted`／`OfTypeCounted`／`InRangeCounted`（0x6f1e6990）／`InRangeOfLocCounted`（0x6f1e6a10）——同体 `apply_counted_enum` | 同上 | 逐候选压槽 7 后判、全数出局；判位＝压槽之后，候选为空不求值 |
| `ForceEnumPlayersCounted`（0x6f1e0dc0；**任务书外**） | `player_trig_geom_natives/player.rs` | 掩码 0／计数 0 |
| `EnumItemsInRect`（0x6f1e0230）／`EnumDestructablesInRect`（0x6f1e0140） | `item_natives.rs`／`doodad_audio_natives.rs` | 仅在引擎会实际调 filter 处（rect 门后、快照非空）加含叶拒、不登记计划；空过滤式照常登记计划（既有状态：计划无排空方——B 段闭合） |

旧拒因常量删除（成死码）：`misc_ui_flow_natives/mod.rs` `FILTER_UNEVIDENCED`、`unit_attrs_natives/mod.rs` `FILTER_UNSUPPORTED`、`player_trig_geom_natives.rs` `FILTER_UNSUPPORTED`。

验收：`tests/battle_boolexpr_e0211/filter_stations.rs` 新增 5 测（直调 `try_call`、无 VM 在场）——`u5_selected_filter_in_arm`、`u5_group_rect_and_type_filters_in_arm`、`u5_group_range_counted_filters_in_arm`、`u5_force_enum_filters_in_arm`、`u5_item_and_destructable_rect_filters_in_arm`：每站三向量（不可达／无叶真＝全收、无叶假＝全出局、含叶＝结构化拒零副作用）＋ctx 槽零残留。

被证据推翻的旧锚改注（依据＝增补Z C7／Z6，注在锚处）：`battle_misc_ui_flow_e0328_bridge.rs` 两处（`GroupEnumUnitsSelected` 拒因断言 `boolexpr vt+0x78`→`boolexpr`；`ForceEnumAllies`／`Enemies` 裸句柄 `0x1234`「非空即拒」→不可达＝置空全过，拒断言改含叶 `Filter(code)`）；`battle_player_trig_geom_e0327.rs` A9（`ForceEnumPlayersCounted` 裸句柄 99 `is_err`→置空全过，另加含叶拒断言）。

## B 段方案

（方案先行——落码前写就，见下文。）

## 未决与未接项

- **未决（B-新①，登记不猜）**：枚举中途被枚举集合增删（过滤函数内建／杀单位）的原版 walker 语义未取证——产品候选为**调用时快照**（既有产品面约定，B 段沿用）；R99 未接项同注。
- U2（`Condition(null)`／`Filter(null)` 叶 `code==0`）与 U3（条件表执行期增删）按任务书不动：B 段臂内叶请求遇 `code==0` 仍 `LEAF_NULL_CODE` 结构化拒。

## 验证结果

### A 段（定向口径；隔离树＝`git archive d09058b6`＋本窗文件，独立 target；全量未跑〔多窗口令〕）

- **先红**：`red-a.log`——5 个新测在 HEAD 上全红（`21 passed; 5 failed`：各站对不可达 filter 仍按旧拒因拒、`EnumItemsInRect` 对含叶不拒）。
- **绿**：`green-a2.log`——`battle_boolexpr_e0211` 26/26、`battle_misc_ui_flow_e0328_bridge` 13/13、`battle_player_trig_geom_e0327` 6/6。
- **定向回归**（rustfmt 后终态复跑 `reg-a2.log`，`cargo test -p war3 --no-fail-fast --test …` 22 个二进制）：**241 passed／0 failed，EXIT=0**——`battle_boolexpr_e0211` 26、`battle_doodad_audio_e0324` 4、`battle_item_e0309` 40、`battle_misc_ui_flow_e0328` 30、`battle_misc_ui_flow_e0328_bridge` 13、`battle_player_trig_geom_e0327` 6、`battle_state_e0211_e0231` 11、`battle_unit_attrs_e0318` 7、`death_source_e0263` 6、`evidence_index_format` 5、`jass_enum_rng_e0269` 19、`jass_tick_exec_e0211_e0231` 18、`jass_trigger_e0211` 5、`melee_armed_e0269` 3、`melee_closure_audit_e0269` 1、`melee_e0278` 11、`melee_parity_e2e_b8` 4、`melee_stopmap_e0269` 4、`trigger_events_e0211` 11、`trigger_journal_e0211_e0231` 5、`variable_events_e0242` 4、`world_entry_script_e0231` 8（R99 的 20 个二进制＋触及域 3 套；`native_coverage_audit_e0211` 另跑见下）。
- **native 覆盖审计**（`a-audit.log`，`--test-threads=1`）：15/15；全表 `ArmedOk=1157 ArmedReject=134`、`common.j` 面 `1108/52`、族表与拒因直方图**与基线逐行相同**（`audit_cmp.py`→`IDENTICAL`；common.j 表另 diff 只差计时行）。任务书预期「ArmedReject 台账与拒因直方图会变」**未兑现**——审计语料不以含叶 filter 武装这些站（直方图无 boolexpr 拒因行），A 段改变的是含叶／不可达 filter 的行为，不计入该口径。
- **melee 停点表**（`stopmap-a/`，只设 `STOPMAP_OUT`）：4/4；四车道 `stops.tsv`＋`stopmap_aggregate.tsv` 哈希与基线 `base-stops.sha` **5/5 相同**。
- `cargo check --workspace --all-targets`（隔离树）：`CHECK_EXIT=0`。
- rustfmt 单文件（`--edition 2021`，CRLF 保持）：本窗改动行就位；`misc_ui_flow_natives/mod.rs`／`unit_attrs_natives/mod.rs`／`battle_boolexpr_e0211.rs` 在 HEAD 即有既存 fmt 差异（非本窗引入，不动）。
- 警告行数与基线相同（21＝21）。
