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

## B 段方案（落码前写就——2026-12-05；只消费 E-0211 增补Z 在档契约，零新取证）

### 判定：在库有可承载形，不改 VM 指令语义

证据侧对应（消费注记Z U1）：`CFilterFunc::eval`→调码体 `FUN_6f1da9a0`→`FUN_6f1bfac0`（先清出参→`0x6f7e2fa0`→EAX 状态码）——即**同一 VM Instance 上压边界帧跑单个进入字**。在库 `stream_vm` 0x15 收尾①（`take_reentrant_calls` 重入排空：共享实例、边界帧、调用局部预算）已是这一执行形的承载，缺的只是「把运行结果回传给尚未返回的 native」这一环。B 段只补这一环：**桥边界续体通道**。

### 通道形状（trampoline＝结果回传蹦床）

- **VM 侧（`stream_vm.rs`，最小面）**：
  1. `NativeBridge` 新增五个**带缺省实现**的方法（既有桥三处零改）：`vm_attend(on)`（VM 运行窗标记——`run()` 入口/出口各一调）；`take_nested_call() -> Option<u32>`（取挂起的嵌套调用请求＝进入字）；`resume_nested(NestedOutcome) -> Result<Slot, NativeUnsupported>`（回填结局、续体到下一次挂起或完成）；`reentrant_run_begin(entry)`／`reentrant_run_end()`（既有重入排空逐条围栏）。
  2. 0x15 臂：`try_call` 返回后进入泵——`Err(e)` 且桥有挂起请求 ⇒ 不立即中止；逐请求：共享实例压边界帧跑进入字（自既有排空循环体抽出 `run_nested_entry`，独立派发计数、`BOOT_OP_LIMIT` 不变）→`resume_nested`；请求取尽后 `Ok(slot)`→槽 0（原路），`Err`→`VmError::NativeUnsupported`（原路）。收尾①②③次序零改。
  3. 0x12 臂：前置／后置两处写监视通知后各入同一泵（通知体 `on_string_array_write` 返回 `()`，泵内 `Err`→`VmError::NativeUnsupported`）。
  4. **挂起以同一结构化拒因为载体**：站在叶处返回 `Err(NativeUnsupported{name, LEAF_NEEDS_VM, 锚=各原生体})` 并登记请求——不参与泵的调用方（直调 `try_call`、未转发新方法的包装桥）得到的仍是 A 段拒因，**无占位槽可泄漏、无半接状态**。
- **核侧（`tick_exec`，新文件 `tick_exec/native/nested.rs`）**：`vm_attended` 旗＋`nested: Vec<ArmFrame>`（**严格嵌套栈**：任一时刻至多栈顶帧持有未取请求；嵌套运行内再挂起＝压新帧，完成后弹栈把终值交还该层 0x15）。`ArmRealm`（`ExprRealm`＋`TriggerRealm`＋`HostAccess` 适配 `TickExecCore`）的 `leaf_request(code)`：`code==0`→`LEAF_NULL_CODE`（U2 现状）；VM 不在场→`LEAF_NEEDS_VM`（A 段行为）；否则登记请求、挂起。进入字非本程序函数＝Z5 门②（句柄不解析→真且不调 VM）由 VM 按 `loaded.funcs` 判定，以 `NestedOutcome::Unreachable` 回填。
- **求值机（纯核 `world_runtime/boolexpr`，不持 VM）**：`ExprRealm::leaf_request`（缺省委派 `eval_leaf`——既有 realm 零改）；`ExprMachine`＝`eval_expr` 的显式续体形（续体栈 AndRight／OrRight／Norm／Not；调用序与短路逐句同 Z2）；`TriggerEvalMachine`＝`evaluate`／`fire` 的续体形（折算环游标活读、AND／OR 累计并行、聚合器读序同 Z3／Z4／Z7）。两机对直写函数**逐位对拍**（E1／E2／E4／E5／E9 向量＋随机树，每叶处挂起）。
- **叶结局口径**（与域层 `CoreRealm::eval_leaf` 及消费注记Z 有意偏差②同约定）：`Ok(exit)`→`Ran{status, out}`（状态码==1 取出参原值，否则 0）；`Err(VmError)`（产品面结构化失败，非引擎返回码）→叶 0、续评、停点由 journal 行承载。嵌套运行内的让步旗标由该运行自己的 0x15 收尾③消费（返 3／4⇒状态码≠1⇒叶 0 续评；挂起的嵌套帧弃置不续跑——注记）。

### 对既有三通道的影响

| 通道 | 影响 |
|---|---|
| 重入排空（TriggerExecute 动作环） | 语义零变（取走序、非 1 中止外层、`ReentrantDrain` 行）；`pending` 改携 `(进入字, 触发器)`，排空逐条经 begin／end 围栏界定 **ctx 槽 2 窗口**（C6／Z7：`TriggerExecute`＝压槽 2→动作环→弹槽 2）——嵌套 `TriggerExecute` 栈式复原（U4 闭合）。无上下文的条目（既有宿主直接压 `pending` 的路径）＝无窗、行为同旧 |
| 子线程（`next_spawned_thread` 族） | 零变 |
| 让步旗标（`take_thread_yield` 族） | 零变（见上「叶结局口径」注记） |
| VM-外 fire 路径（域层 `fire_trigger`／`drain_action_entries`） | 零变 |

### journal 步

- 嵌套叶运行逐条落 **`ConditionRun{trigger, entry, outcome}`**（过滤叶 `trigger=0`）——复用既有变体：停点表 T-ERR／T-EXIT 规则自动覆盖，`stopmap/{select,synthetic}.rs` 穷尽 match 零改、无新变体。
- 臂内枚举动作（物品／可破坏物 `action_entry` 逐件）落 **`ActionRun{entry, outcome}`**（复用）。
- `Dispatched` 行照旧由各 fire 站调用点落（RemovePlayer／`SetIntegerGameState`）；`ReentrantDrain` 不变。

### 站与落法

| 站 | 续体 | ctx 槽窗 |
|---|---|---|
| `TriggerEvaluate(t)`（0x6f1f90e0） | `TriggerEvalMachine`（evaluate）；**不增计数** | 槽 2＝t（C6） |
| 臂内 fire：`native/players.rs` RemovePlayer、`native/game_state.rs` `SetIntegerGameState`→`variable_events.rs` `notify_integer_write`（`notify_string_write` 同步改为 realm 泛化） | 分发站拆 `dispatch_pre`（逐门）→`TriggerEvalMachine`（fire）→`dispatch_post`；`dispatch_in`＝三段顺序拼接（行为逐位不变） | 槽 2＝目标触发器（分发站四压之 {2,trig,0}）；槽 3–6 沿留（fire 桶型定源待证，审计拒因在册） |
| 组枚举九站：`GroupEnumUnitsSelected`／`InRect`／`OfType`／四 `*Counted`／`InRange`／`InRangeOfLoc`／`OfPlayer`（R99 四站由一次性判定改逐候选） | 逐候选：门读数→压槽→`ExprMachine`→过则留→弹槽 | 槽 7（单位）；`*Counted` 的上限门→去重→计数次序同在档 |
| 力枚举四站：`ForceEnumPlayers`（R99 同改）／`ForceEnumPlayersCounted`／`ForceEnumAllies`／`ForceEnumEnemies` | 逐候选压槽 8→`ExprMachine`→弹槽 8→后置判定（联盟／计数） | 槽 8（玩家） |
| `EnumItemsInRect`／`EnumDestructablesInRect` | 逐件：压过滤槽→`ExprMachine`→过且有动作→压枚举槽→嵌套跑动作→弹枚举槽→弹过滤槽（VM 在场＝同步执行、不登记计划；VM 不在场＝照旧登记计划——既有状态） | 槽 0xe／0xd；槽 9／0xc |

外壳语义零改（句柄解析失败早退、清掩码／清组次序、计划登记）。

### 被否方案

1. **native 体内直接嵌套跑 VM**：桥是 VM 的被调方，`try_call` 期间 `&mut dyn NativeBridge` 独借——须擦除生命周期的裸指针或把 VM 句柄穿过十余个 native 模块；不安全且动则改指令面。
2. **第二 VM 实例**：同一 `TickExecCore` 被两 VM 借用＝别名；引擎为同一 Instance（Z5「两个 this」：槽栈对象与调码宿主同属 `[0x6fbe4238]`）。
3. **线程／协程**：引擎为同步直调，无挂起续跑面。
4. **从头重放＋叶值备忘**：重放须重执行 native 前半段门读数（位置／类型门在过滤函数副作用后漂移＝时间旅行差），journal 须两态；否。
5. **改 `try_call` 返回类型为控制流**：破坏既有桥实现；改以拒因为挂起载体（见上）。

### 验收输入／预期（先红后绿；`tests/battle_boolexpr_e0211/`）

- `machine.rs`（向量级）：`ExprMachine`≡`eval_expr`、`TriggerEvalMachine`≡`evaluate`／`fire`——E1／E2／E4／E5／E9 向量＋随机树，逐叶挂起续跑，叶调用序逐项相等。
- `nested.rs`（产品 e2e，真编译 JASS 经 `TickExecDomain::run_named`）：
  1. 臂内 `TriggerEvaluate(t)` 带叶：返回真值；两计数不变；条件函数内 `GetTriggeringTrigger()==t`；journal `ConditionRun` 行。
  2. 臂内含叶过滤式：`GroupEnumUnitsInRange(…, Filter(function F))`，F 读 `GetFilterUnit()` 决定去留；`And(假叶, 叶2)` 短路——叶2 零调用；过滤函数内再调含叶枚举（嵌套深度 2）。
  3. 物品／可破坏物枚举：逐件动作执行、`GetEnumItem()`／`GetFilterItem()` 读回、不过件不跑动作。
  4. 臂内 fire：`RemovePlayer` 触发带叶条件的触发器——条件函数运行、真则动作在 0x15 尾执行且槽 2 窗口读回。
  5. `TriggerExecute` 槽 2 窗口：动作内 `GetTriggeringTrigger()==t`；嵌套 `TriggerExecute(t2)` 后外层余下动作回到 t。
  6. 叶状态码≠1（条件函数内整除零）→叶 0 续评、journal T-EXIT 行；叶内 native 结构化拒→叶 0 续评、journal 行落 `Err`。
  7. 无 VM 在场的直调 `try_call`：仍为 A 段结构化拒（`filter_stations.rs` 五测原样绿）。
- 旧锚改注：`domain::in_arm_leaf_evaluate_is_structured_stop_and_execute_skips_conditions`（臂内带叶 `TriggerEvaluate` 由拒转真求值）、`product::c7_filter_in_arm_enum` 的含叶段（直调面保持拒）；`c2_host_level_leaf_is_structured_stop`（宿主层）不动。
- VM 核套件（`stream_vm`／`jass_vm*` 全取）逐位不变；同域定向 22 二进制；审计前后差；停点表对基线（只设 `STOPMAP_OUT`）。

### 前提核对补记（读码所得，如实披露）

- **写监视（串线）在产品内无调用方**：`TickExecCore` 未实现 `on_string_array_write`、不持 `VariableEventRegistry`（`TriggerRegisterVariableEvent` 走 `trigger_events` 注册族 catch-all，E-0242 U-VE-3「运行期串域 varName 桥解析」沿留）——B 段只把 `notify_string_write` 改为 realm 泛化（宿主包装函数行为不变），**不接产品调用方**（非 U1／U4 面，登记未接）。产品可达的写监视臂内 fire 站＝`SetIntegerGameState`→`notify_integer_write`（GameStateEvent 整数线）。
- `trigger_host.rs` `pending` 元素形 `Vec<u32>`→`Vec<(u32, i32)>`：`take_pending_action_entries` 仅 `native.rs` 一处消费。

## B 段实现范围（已落码；判定＝在库有可承载形，VM 指令语义零变化）

**通道形状**（与上「B 段方案」文字的出入就地标注）：

- **VM 侧**（`stream_vm.rs`——改动限定在通道所需最小面）：`NativeBridge` 新增五个带缺省实现的方法（`vm_attend`／`take_nested_call`／`resume_nested`／`reentrant_run_begin`／`reentrant_run_end`）与 `NestedOutcome{Unreachable, Ran(Result<VmExit, VmError>)}`，既有桥三处零改；`run()` 入口／出口各一调 `vm_attend(true/false)`；既有重入排空循环体抽出 `run_nested_entry(entry)`（边界帧＋独立派发计数＋`BOOT_OP_LIMIT`——重入排空与续体泵共用的唯一嵌套执行面）；续体泵 `settle_native` 只挂在 0x15 臂 `try_call` 返回之后（方案里的 0x12 臂写监视泵**未落**——产品内无 `on_string_array_write` 实现方〔仅测试桥〕，按最小面不留，0x12 臂对 HEAD 零差；见未接）；收尾①逐条围栏。无挂起请求时泵原样返回 native 结局——指令语义零变化，收尾①②③次序零改。
- **挂起载体**（方案文字出入：方案写「`Err(e)` 且桥有挂起请求 ⇒ 不立即中止」，落码更简）：站在叶处返回同一结构化拒因（`LEAF_NEEDS_VM`，锚＝各原生体）并登记请求；泵以 `take_nested_call()` 取请求，取到即以 `resume_nested` 的结局覆盖先前的拒因值，取不到＝原拒因照旧上抛。不参与泵的调用方（直调 `try_call`、未转发新方法的包装桥）仍得 A 段拒因——无占位槽可泄漏、无半接状态。
- **核侧**（新文件 `tick_exec/native/nested.rs`）：`NestedState`＝帧栈（严格嵌套：嵌套运行内再挂起＝压新帧，完成弹栈把终值交还该层 0x15）＋未取请求＋已取请求栈（每层记帧深／批深——深度 2 续体回填用）＋重入批栈＋围栏＋ctx 槽 2 窗栈。`vm_attend(false)`＝弃置未回填帧、清批与围栏、逆序复原全部槽 2 窗（零残留）。`ArmRealm::leaf_request(code)`：`code==0`→`LEAF_NULL_CODE`（U2 现状不变）；无 VM 在场→`LEAF_NEEDS_VM`；否则登记 `Pending{entry, kind}` 挂起。
- **纯核求值机**（`world_runtime/boolexpr/machine.rs`；`boolexpr/mod.rs` 加 `pub mod machine`＋`ExprRealm::leaf_request` 缺省＝委派 `eval_leaf`——既有 realm 零改）：`ExprMachine`＝`eval_expr` 的显式续体形；`TriggerEvalMachine`＝`evaluate`／`fire` 的续体形（`EvalKind::{Evaluate, Fire}`）。

**站与落点**：

| 站（原生体） | 落点 | 落法 |
|---|---|---|
| 臂内 `TriggerEvaluate(t)`（0x6f1f90e0） | `native.rs` `try_call`→`nested.rs` `trigger_evaluate_in_arm` | `EvaluateFrame`：窗＝槽 2 压 t（C6）→`TriggerEvalMachine(Evaluate)`；两计数不增；叶逐条落 `ConditionRun{trigger=t, entry, outcome}`；VM 不在场→宿主层一次性判定（原路，含叶结构化拒） |
| `TriggerExecute` 动作槽 2 窗（U4） | `trigger_host.rs`：`PendingAction{entry, trigger}`／`take_pending_actions()`（旧 `take_pending_action_entries()` 保留＝`Vec<u32>` 投影）；`native.rs` `take_reentrant_calls` | 条目携触发器；`ReentrantDrain{entries}` 行形不变；逐条围栏 `reentrant_run_begin/end` 界定窗，与续体帧共用一张窗栈（压入序即嵌套序、复原逆序）；无上下文条目（宿主直接压 `pending` 的既有路径）＝无窗、行为同旧 |
| 组枚举十站 | `collections.rs`（`GroupEnumStation`：`GroupEnumUnitsInRange` 0x6f1e6960／`InRangeOfLoc` 0x6f1e69d0／`OfPlayer` 0x6f1e6b10）、`q5_q6.rs`（`InRect`／`OfType`／四 `*Counted`——同体 `apply_counted_enum`）、`select.rs`（`GroupEnumUnitsSelected` 0x6f1e6bf0） | VM 在场＝`EnumStation`＋`EnumFrame` 逐候选：过滤前门（空间门／类型门／`*Counted` 上限与去重／Selected 选表）→入窗压槽 7→`ExprMachine`→收录判定→出窗弹槽 7，假件出窗；R99 四站（`InRange`／`InRangeOfLoc`／`OfPlayer`／`ForceEnumPlayers`）由一次性判定改逐候选 |
| 力枚举四站 | `collections.rs`（`ForceEnumStation`：`ForceEnumPlayers` 0x6f1e0d90）、`player.rs`（`ForceEnumPlayersCounted` 0x6f1e0dc0）、`world_aux.rs` `force_enum`（`ForceEnumAllies`／`Enemies` 0x6f1e0d10／0x6f1e0d50） | 逐候选：清掩码先行→压槽 8→`ExprMachine`→弹槽 8→槽状态门／联盟判定→置位计数；`Counted` 独立计数（上限满即止） |
| `EnumItemsInRect`（0x6f1e0230）／`EnumDestructablesInRect`（0x6f1e0140） | `item_natives.rs` `ItemEnumStation`／`doodad_audio_natives.rs` `DestructableEnumStation` | VM 在场＝逐件：nil rect 无动作→快照→压过滤槽（0xe／9）→`ExprMachine`→过且有动作→压枚举槽（0xd／0xc）→嵌套跑动作（`ActionRun{entry, outcome}`）→弹→弹，不登记计划；无 VM 在场＝A 段路径（登记计划、含叶结构化拒） |
| 臂内 fire 两站 | `players.rs` `PlayerResultStation`（RemovePlayer，锚 0x6f1f2db0）、`game_state.rs` `GameStateWriteStation`（`SetIntegerGameState`，锚 0x6f1f5ac0） | VM 在场＝`FireFrame` 逐目标：`dispatch_pre`（类型门→启用→特殊键 0x80274→源有效）→窗＝槽 2 压目标→`TriggerEvalMachine(Fire)`→`dispatch_post`（计数；动作入 0x15 尾嵌套环）→关窗→`Dispatched` 行；叶位结构化停（U2 等）＝该目标 `Dispatched{EvalBlocked}`（与宿主层同结局形），非 native 级停 |
| 分发站三段拆分 | `trigger_events/dispatch.rs`：`PreGate`／`dispatch_pre`／`ActionRing{FireRing, NestedRing}`／`dispatch_post`；`dispatch_in`＝三段顺序拼接 | VM 外 fire 路径行为逐位不变（`FireRing`＝宿主 fire 环，原路） |
| 写监视命中迭代器 | `variable_events.rs`：`GameStateEventRegistry::integer_write_hits(state, new)`＋自由函数 `hits_in` | 方案文字出入：未把 `notify_string_write` 泛化为 realm 形，改为抽出命中迭代器（两包装函数与臂内 fire 站共用同一命中判定，包装函数行为不变）——串线写监视产品内无调用方（见未接） |

journal：叶＝`ConditionRun{trigger, entry, outcome}`（过滤叶 `trigger=0`）、枚举动作＝`ActionRun{entry, outcome}`、进入字不可达＝无行（叶值＝真且不调 VM——Z5 门②）；全部复用既有变体，无新变体。

**有意偏差与披露**：

1. **臂内 fire 的无叶目标也走续体帧**：VM 在场时 `RemovePlayer`／`SetIntegerGameState` 命中目标一律经 `FireFrame`，动作入 0x15 尾嵌套环。**行为变化如实登记**：此前臂内 `SetIntegerGameState` 命中触发器的动作被推入宿主 fire 环延后执行，现于 0x15 尾同步执行——依据 C6 `fire`（0x6f27c020：`evalCount++`→…→`execCount++`→动作环，分发站调用内同步执行），时位与 `TriggerExecute` 的 0x15 尾排空同形；在库无测试锚定旧时序（审计／停点表／同域套件零差）。
2. 力枚举逐候选路的门序＝力句柄门先于过滤（读自同核外壳序；0x6f1e0d90 原生体内的门序未逐字节核——登记未决）。
3. 候选集＝调用时快照（B-新①，沿既有产品面约定）。
4. `EnumItemsInRect`／`EnumDestructablesInRect` 在 VM 在场时不再登记 `enum_plans` 计划（计划此前无排空方）。
5. 叶结局口径（与域层约定②同）：`Err(VmError)`＝叶 0 续评、journal 行落 `Err`；嵌套运行内的让步旗标由该运行自己的收尾③消费（返 3／4⇒状态码≠1⇒叶 0 续评；挂起的嵌套帧弃置不续跑）。
6. 文件面外出入（均在 A 段披露清单或 B 段域内，未碰 UANIM-W 在途文件）：`player_trig_geom_natives.rs`／`player.rs`、`misc_ui_flow_natives/{select,world_aux}.rs`、`unit_attrs_natives/q5_q6.rs`、`item_natives.rs`、`doodad_audio_natives.rs`、`world_runtime/boolexpr/`。

**验收套件**（`tests/battle_boolexpr_e0211/`，套件合计 47＝A 段 26＋B 段 21）：

- `machine.rs` 8 测：E1／E2／E4／E5／E9 向量＋随机树／随机条件表——两机对直写函数逐位对拍（逐叶挂起续跑、叶调用序逐项相等）＋无挂起续体＝协议错。
- `nested.rs` 13 测（真编译 JASS 经 `TickExecDomain::run_named`）：臂内 `TriggerEvaluate` 带叶同步求值（条件函数内 `GetTriggeringTrigger()==t`、两计数不增、`ConditionRun` 行）；叶状态码≠1 计假并留 journal 行；`TriggerExecute` 动作槽 2 窗与嵌套复原；臂内结构化停关窗；叶内动作环中止零残留；组十站逐候选（留集／调用次数／槽 7 压弹复原／`*Counted` 去重）；短路序（假左叶→右叶零调用）；过滤函数内再调含叶枚举（深度 2，槽 7 复原）；力四站逐候选（掩码／计数）；物品·可破坏物回调同步（`GetEnumItem`／`GetFilterItem` 读回、不过件不跑动作）；臂内 fire RemovePlayer（叶→动作环→槽 2 窗）；空码条件＝`Dispatched{EvalBlocked}` 非 native 级停；`SetIntegerGameState` 写监视。
- 旧锚改注（依据＝增补Z C2／C6／Z7）：`domain::in_arm_leaf_evaluate_runs_leaf_and_execute_skips_conditions`（旧名 `…_is_structured_stop_…`——臂内带叶 `TriggerEvaluate` 由拒转真求值，改注并随行为更名；后半句「execute 不评条件」仍成立）；`product::c7_filter_in_arm_enum` 含叶段不动（直调面保持拒）；`c2_host_level_leaf_is_structured_stop`（宿主层）不动。

## 未决与未接项

- **未决（B-新①，登记不猜）**：枚举中途被枚举集合增删（过滤函数内建／杀单位）的原版 walker 语义未取证——产品候选为**调用时快照**（既有产品面约定，B 段沿用）；R99 未接项同注。
- **未决（B-新②，登记不猜）**：`ForceEnumPlayers`（0x6f1e0d90）等力枚举站「力句柄门先于过滤」的门序读自同核外壳序（E-0328 Q2／E-0327 ② 给的是 Allies／Enemies／Counted 的步序），该原生体内的门序未逐字节核——零新取证，留待取证窗。
- **未接（非本窗 U1／U4 面）**：串线 VariableEvent 写监视整线未接——产品内无调用方（`TickExecCore` 未实现 `on_string_array_write`、不持 `VariableEventRegistry`，`TriggerRegisterVariableEvent` 走注册族 catch-all——E-0242 U-VE-3「运行期串域 varName 桥解析」沿留），VM 侧 0x12 通知后的续体泵亦未落。B 段只把命中判定抽为迭代器 `hits_in`（两包装函数与臂内 fire 站共用）；接线时须同时补调用方与 0x12 臂的续体泵。
- **沿留（臂内 fire 的源上下文）**：分发站四压中槽 3–6（源／源句柄／键）在 RemovePlayer／`SetIntegerGameState` 臂内 fire 仍未承载（fire 桶型定源产品面待证——审计拒因「ctx 槽 3 缺席」在册）；B 段只承槽 2 窗口。
- U2（`Condition(null)`／`Filter(null)` 叶 `code==0`）与 U3（条件表执行期增删）按任务书不动：B 段臂内叶请求遇 `code==0` 仍 `LEAF_NULL_CODE` 结构化拒（臂内 fire 路径表现为该目标 `Dispatched{EvalBlocked}`）。
- 无 VM 在场的直调桥（`try_call` 直调、未转发续体方法的包装桥）对含叶式仍为结构化拒——设计如此（挂起以拒因为载体），非未接。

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

### B 段（定向口径；隔离树＝`git archive d09058b6`＋本窗文件、独立 target；收班前 HEAD 移至 `ca20d90d`〔UANIM-W R100 入库，与本窗 38 文件零重叠〕后换基重验；全量未跑〔多窗口令〕）

- **先红后绿（逐段）**：B1 求值机——首跑 28 过／6 败（`green-b1.log`：两机未落）→34/34（`green-b1b.log`）；B2 臂内 `TriggerEvaluate`——`red-b2.log` 34 过／2 败→35 过／1 败（余一败＝旧锚 `domain::…_is_structured_stop_…` 待改注）；B3 槽 2 窗——`red-b3.log` 35 过／2 败→39/39（`green-b3.log`）；B4 枚举站——`red-b4-toggle.log`（站改回一次性判定＝A 段拒因）39 过／5 败→44/44（`green-b4.log`）；B5 臂内 fire——`red-b5.log` 45 过／2 败→47/47（`green-b5.log`）。
- **终态**：`green-b6a.log`（陈旧注释清理）／`green-b6-final.log`（旧锚更名）均 47/47。
- **定向回归**（旧基 `d09058b6`＋本窗终态文件，`reg-b6b.log`，`cargo test -p war3 --no-fail-fast --test …`）：**47 个二进制 555 passed／0 failed，EXIT=0**——R99 的 20 个二进制＋触及文件域 4 套（`battle_misc_ui_flow_e0328` 30、`battle_doodad_audio_e0324` 4、`battle_unit_attrs_e0318` 7、`player_result_e0266` 4）＋VM 核套件与其余域 23 套（`jass_vm_exec_e0211` 7、`jass_stream_e0211` 19、`jass_compiler_e0211` 39、`jass_rng_core_e0253` 15、`game_client_script` 7 等；清单 `reg-list.txt`）。逐段中间回归：`reg-b4.log` 21 二进制 215 过、`reg-b5.log` 23 二进制 226 过。
- **换基重验**（HEAD `ca20d90d`）：隔离树以 `d09058b6..ca20d90d` 差分（剔除本窗文件，29 件）换基；纯 `ca20d90d` 新基线＝审计 15/15、全表 55 行与旧基线逐行相同（`audit_cmp.py`→`IDENTICAL`），停点表 5/5 与旧基线同哈希（`base-c2-*`／`stopmap-base-c2/`）。本窗终态换基读数见下条「终态换基」。
- **终态换基**（`ca20d90d`＋本窗终态文件；清增量缓存后全量重建该包产物，`final-c3.out`／`reg-c3.log`）：审计 15/15 对新基线 `IDENTICAL`（全表 ArmedOk 1157／ArmedReject 134、`common.j` 1108／52）；停点表 4/4、5/5 与基线同哈希；`cargo check --workspace --all-targets` `CHECK_EXIT=0`（警告行 128＝128，零新增）；定向回归 **47 个二进制 555 passed／0 failed，EXIT=0**——逐二进制读数与旧基 `reg-b6b.log` **逐项相同**。提交父＝`eb79d3ca`（UANIM-W 文档补记，对 `ca20d90d` 零 `crates/` 改动——代码树与换基验证基相同）。
- **native 覆盖审计**（`--test-threads=1`）：15/15；全表与族表、拒因直方图对基线**逐行相同**（`audit_cmp.py`→`IDENTICAL`）——审计按武装口径计，本段改变的是含叶式的臂内行为，不计入该口径。
- **melee 停点表**（只设 `STOPMAP_OUT`、未设 `STOPMAP_FRAMES`）：4/4；四车道 `stops.tsv`＋`stopmap_aggregate.tsv` 对基线 **5/5 哈希相同**（本段无新增停点、无需重嵌）。
- `cargo check --workspace --all-targets`：`CHECK_EXIT=0`；本窗文件零新增告警（警告行 128＝128）。首跑抓出本窗三处新告警——`EvaluateFrame` 可见性低于 `ArmFrame`、`FireFrame::station` 未用、测试未用 import `VmExit`——当场清零后复跑。
- rustfmt 单文件（`--edition 2021`，CRLF 保持）：本窗全部触及文件就位；`stream_vm.rs` 两处 HEAD 既存差异（子线程代码段）不动。
- **VM 核套件逐位不变**：`jass_vm_exec_e0211`／`jass_stream_e0211`／`jass_compiler_e0211`／`jass_rng_core_e0253`／`game_client_script` 与 R99 同域套件原样绿（读数见上）。
- clippy 未跑（任务书验证口径未列；多窗口期不跑整树门）。
- **收班对账补跑**（提交 `8fc54a9c` 之后）：按自动发现二进制归一复核任务书「VM 核套件（grep `stream_vm`／`jass_vm` 全取）」＝39 个，上列清单**漏 `battle_quest_board_e0311`**（其子模块目录去 `battle_` 前缀，按同名目录 grep 所漏）；按触及模块另复核域套件，漏 `receive_damage_e0240`／`tick_runtime_e0231`。三套连同经 `tests/common` 间接引用 VM 核、运行期会执行 JASS 的 16 套在主目录 `target/` 补跑（`reg-supp.log`，HEAD `8fc54a9c`）：**19 个二进制 192 passed／0 failed，EXIT=0**（`battle_fmod_e0330` 9、`battle_prod_attack_gather_r75` 4、`battle_quest_board_e0311` 13、`battle_unit_anim_e0332` 19、`camera_state_e0213` 15、`camstate_e0213` 16、`entity_model_binding_e0229_e0235` 9、`entity_render_e0235` 9、`evtctx_e0206` 8、`game_host_chain_e0212_e0209` 5、`jass_e0211` 7、`netcmd_pump_e0210_e0178` 5、`receive_damage_e0240` 19、`replay_playback_e0214` 8、`save_write_orch_e0092` 10、`tick_runtime_e0231` 25、`world_scene_e0249` 5、`world_scene_e0281` 4、`world_scene_threemaps_e0282` 2）。经 `tests/common` 间接引用的其余约 166 套（菜单／渲染／存档等域）未逐个跑——归全量门（多窗口令未跑）。

**VM 核改动面复核（收班前）**：0x12 臂两处写监视通知后的续体泵**已撤**——产品内无 `on_string_array_write` 实现方（仅测试桥），该泵无承载路径，按「`stream_vm.rs` 改动限定在通道所需最小面」不留；0x12 臂对 HEAD 零差。串线写监视整线＝未接（调用方与 VM 侧泵一并登记）。

**误跑披露（如实）**：B4 期间一次驱动脚本调用漏带 `--test` 参数，在隔离树跑了 `cargo test -p war3 --no-fail-fast` 整 crate（`pre-b4.log`，366 个二进制）：3893 过／3 败——2 败＝当时在写的 B4 新测（预期红），1 败＝`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（菜单线在册基线红：part#9 像素数 2991≠2990；纯 HEAD 隔离树单跑复现〔`e0307-recheck.log`〕，与本窗文件面无关）。该次是单 crate 而非整树门（非 `--workspace`、非 `war3rs.ps1`），耗时约 10 分钟、独立 target 不占主目录锁，仍属违反「不跑全量」令的无意执行；此后驱动脚本一律显式清单。

**过程事故（自纠，如实入记录）**：

1. `EnumFrame::run` 叶回填值 0 时未出窗→同候选死循环（分配 11.8 GB 后栈溢出中止）——修：`v == 0` 即出窗。
2. 已取请求单槽被内层取走→深度 2 续体回填失败——修：已取请求栈（每层记帧深／批深）。
3. `EvaluateFrame::run` 出错路径未关槽 2 窗（U2 泄漏）——修：出错前关窗；窗统一入窗栈逆序复原。
4. 换基重验首轮踩**陈旧构建坑**：`sync.py` 用 `copy2` 保留源 mtime，「纯 HEAD 基线构建→回填本窗旧 mtime 文件」被 cargo 判 fresh，拿基线库编本窗测试（E0432 unresolved import＝陈旧构建症状，非码错）——该轮读数（`c2-*`／`reg-c2.log`）作废；修：同步后置 mtime 为当前时刻，重跑。
5. `reg.sh` 尾行引号缺失致脚本退出码 2（测试本体已跑完 `EXIT=0`）——修脚本重跑。

**未提交说明**：`.local/boolexpr2-w/` 隔离树与日志不入库（`.local/` 为本地工场目录）；`head-delta.patch` 等中间件收尾清理。
