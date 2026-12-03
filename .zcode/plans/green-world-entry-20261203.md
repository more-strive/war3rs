# GREEN-W：world_entry_script_e0231 两处过时断言按证据重锚＋拒面样板改桥级台账动态取样（2026-12-03）

- 窗口性质：纯消费写码，只动测试面（零 REA job、零 War3.exe 启动/attach、零 `crates/war3/src/` 改动）
- 开工基线：`HEAD = origin/main = 12a61a17`（`git fetch` 后核同）；任务书引用提交 `12a61a17`/`a927d961`/`22f6196b`/`5acbe048` 均在 origin/main 可见（`merge-base --is-ancestor` 四真）
- 目标二进制：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（`sha256sum` 实测同值）
- 工作树：开工仅 `.zcode/plans/parallel-development-prompts-20261203.md` 未跟踪（派工档），无他窗在途 `crates/` 改动→主目录直跑
- 收班 HEAD（提交前）：`dbf39e2f`＝`origin/main`（期间他窗入库见「验证结果·基线口径」；`crates/` 相对开工基多他窗 R101 `a0ea9960`，与本窗面零交集）

## 目标

1. `crates/war3/tests/world_entry_script_e0231.rs`：R80（`22f6196b`，E-0328 M5 Preload 族入桥）后 main 不再停 Preload——两处过时断言（`NativeUnsupported { name: "Preload", anchor: 0x6f1f_2020 }` 与 bin 针 `script main: stop Preload @ 0x6f1f2020`）按证据重锚；746–800 行四族容器钉值逐项判依据。
2. `crates/war3/tests/common/` 加只读助手：`NATIVE_TABLE × TickExecCore::try_call(名, 空参)` 现场分出当下 `TableUnsupported` 再取样；替换 `jass_tick_exec_e0211_e0231.rs` 两处硬编码 GetAttacker／ForceEnumAllies；全仓同型硬编码逐处同改。

## 证据 ID 与依赖（在库，零新取证）

- E-0328 `docs/evidence/e0328.md` §5.3（Preload 族：`Preload(path)` 按后缀分流、`PreloadEnd(timeout)`）、M5（内存队列＋PreloadFiles 脚本生成）、消费注记一增补一第 2/3 条（`PreloadEnd` 毫秒＝`mulss 1000.0f`→`__ftoui3`；Start/End/EndEx 写同一槽 `[mgr+0x10]`）
- E-0269 `docs/evidence/e0269.md` §1（点火链：main 内同步完成，`InitTrig_Melee_Initialization`＝CreateTrigger＋TriggerAddAction 零事件注册）、§3（评估链/七槽表/`[+0x74]` 全支写；fire 站 `INC [trig+0x58]`）、§4（消费桥推断：新触发器根 kind∈{2,6} AND 折算、零条件＝true）、§8（TRAIN_FINISH 键 `0x80222`）、§9①⑤⑥(a)（Booty main 全程码 1 的条件与验收向量）
- E-0245 `docs/evidence/e0245.md` §2（联盟族契约＋ConfigureNeutralVictim 验收）、§3（`+0x270` 槽状态显式输入缺省 EMPTY）、§4（Rect）、§5（Force 位掩码与 ForceEnumPlayers 槽状态门重建）、§6（SetPlayerTechMaxAllowed GetOrAdd＋`[记录+0x18]`）、§7（Filter 每调一句柄）、§8（四读侧写方沿留）、§12 落码注记
- E-0253 `docs/evidence/e0253.md` §9 #4（GetPlayerTechMaxAllowed＝min(全局上限,记录值)，核未逐沿留——未决依据）
- E-0231 `docs/evidence/e0231.md` 事实J/K（族1 到期＝族当前时刻＋timeout；TimerStart 执行链）
- 实现只读对照：`script_runtime/stream_vm.rs`（`VmExit.dispatched`＝调用局部 op 计数、重入环不累加）、`script_runtime/trigger_host.rs`（TriggerEvaluate 无点火头 ++；聚合器全支写）、`script_runtime/tick_exec.rs`、`script_runtime/misc_ui_flow_natives/flow_save.rs`、`world_runtime/misc_ui_flow/flow_save.rs`

## 查库结论（开工取证样，写码前）

- **Preload 停点来历**：`941bb0f0`（2026-11-18 E-0269 §4 消费桥刀）引入「main 深入 melee 动作环停首个 Unsupported」；该读法只存在于本测试文件（`docs/evidence`、`evidence/summaries`、其余测试零命中）。
- **本车道语料＝war3.mpq 被覆盖份，非 E-0130 生效档**：`LaneStore`／bin `BinScriptStore` 均「地图档优先、war3.mpq 兜底」，common.j/blizzard.j 取自 war3.mpq（RoC 时代版本）。`Preload(...)`×11＋`PreloadEnd(0.5)` 只在 war3.mpq 版 blizzard.j 的 `MeleeStartingUnits`；生效档（War3Patch）只有 `Preloader("scripts\\SharedMelee.pld")`，无 `Preload` native 调用。身份在库锚：`jass_stream_e0211::corpus_boot_chain_booty_bay`（common.j 113082 B／blizzard.j 296643 B／war3map.j 21075 B／chain_hash `0x7f53_602d`＝「war3.mpq 被覆盖份」，`game_client_script.rs` 注记生效链 `0x8dca_80b4` 必异）。本窗只读抽取复核（`evidence/parsers/ev-p2-initbase_scripts.py::Arch` 原语，脚本留 `.local/` 不入仓）：
  - common.j（war3.mpq `scripts\common.j`）113082 B sha256 `e767bed7b4b22776dba6aa7d7f0aac5058fa8b124a62b7289686f5f90da744a9`
  - blizzard.j（war3.mpq `scripts\blizzard.j`）296643 B sha256 `72d5b109657ef36fbea393d99a45f1726ffd2a8c185eee4a6e1618cd942e470d`
  - war3map.j（war3.mpq `(2)BootyBay.w3m`→HM3W→MPQ@0x200）21075 B sha256 `e040822df5c90880dce47c9a22b6943089f3019e52cc40d3a2c45923b93c7b10`（与 E-0245 §1 登记值同）
  - 生效档对照（仅判读用，非本车道语料）：common.j War3Patch 166690 B `9cb04da1…`、blizzard.j War3Patch 451847 B `d290865b…`（与 E-0245 §1 登记值同）
  - 与生效档的差异（去注释/空白文本比）：`MeleeStartingUnits`/`InitBlizzard`/`InitBlizzardGlobals`/`InitSummonableCaps` 文本不同；`InitNeutralBuildings`/`RunInitializationTriggers` 在 war3.mpq 版 blizzard.j 无定义（后者在 war3map.j）；`ConfigureNeutralVictim`/`InitMapRects`/`InitDNCSounds`/`ConditionalTriggerExecute`/`ReducePlayerTechMaxAllowed` 文本全同。native 契约（E-0245 §2–§8 等）是逐 native 的、与语料版本无关；**调用序列按本车道语料机械展开**。
- **桥级台账现状**（`NATIVE_AUDIT_NAMES=1 cargo test --workspace --test native_coverage_audit_e0211 -- --nocapture`，`.local/green-world-entry-20261203/ledger-names.log`）：ArmedOk=1199／ArmedReject=52／TableUnsupported=40／NotInTable=0／Panic=0；TableUnsupported＝「其他」5（ForceEnumAllies/ForceEnumEnemies/GetAttacker/GetConstructedStructure/GetRescuer）＋「地形/可通行/水面」2（SetWaterBaseColor/SetWaterDeforms）＋「物品」33。
- **机械前提**（Python 同规则先算，测试内同规则复算）：本车道语料 main 同步路径静态闭包 42 native、八链动作环闭包（根 `Trig_Melee_Initialization_Actions`）63 native，二者与 TableUnsupported 名集**零交集**。
- **同型硬编码全仓 grep**（`表内未转录体|未取证体|拒面样板|当拒面|作拒面|拒面示例|拒面清单|同 f50158f5|TableUnsupported 体|Unsupported 示例|未支持 native 示例|表外名锚|实现体未取证`＋五名 `try_call(...).unwrap_err()`）：
  - 同型（拿当下未取证 native 当拒面样板）＝仅 `jass_tick_exec_e0211_e0231.rs` 两处（GetAttacker／ForceEnumAllies）→ 本窗改动态取样。
  - 非同型、不动：`battle_misc_ui_flow_e0328_bridge.rs`（`table_unsupported_set` 5 名 VA 表与「TableUnsupported 仅此 5 名」精确集锁）、`native_coverage_audit_e0211.rs`（`UNSUPPORTED_E0328` 审计锁）、`melee_e0278.rs`（E-0278 带证据结构化拒清单）、`melee_closure_audit_e0269.rs`（台账打印，不锁名）——这些是各自面的**台账精确集锁**，入桥时由消费窗按证据改判是其设计用途，改动态取样即失效。`jass_runtime_e0211.rs`（`jass::runtime` 独立白名单面）与 `jass_vm_exec_e0211.rs`（`vm_exec` 域闭合法面锚）属另两个 VM 域的自有面，非桥级拒面样板。

## 实现范围

零 REA job、零 War3.exe 启动/attach、零 `crates/war3/src/` 改动、台账（`docs/TRACKS.md` 等）既有节未动。文件面内改动如下。

### A. `crates/war3/tests/common/`（新只读助手；`mod.rs` 登记＋文档 7 行）

- `native_ledger.rs`（新，111 行）——桥级台账只读取样。`table_unsupported()`＝`war3::jass::NATIVE_TABLE` 全名序逐名 `TickExecCore::try_call(名, 空参)`，分类口径与 `native_coverage_audit_e0211.rs::probe` 逐字同（空参 `Ok`＝ArmedOk；结构化拒措辞「不在注册表」＝NotInTable、「实现体未取证」/「仅 AI 块注册」＝TableUnsupported、其余＝ArmedReject；`catch_unwind` 发散＝Panic 且宿主整体换新），返回当下 `TableUnsupported` 名集（名／锚／措辞）；`pick_unsupported()`＝名字序首个，全表清零返 `None`。每次新核现场分、不缓存。
- `jass_corpus.rs`（新，256 行）——JASS 语料机械解析（纯标准库、零行为实现）：函数体行表／native 声明集／行内调用名与 `function X` 引用名／全位置调用闭包（可带行过滤）／`if` 深度与分支深度／常量右值与 `Convert*` 实参／行内调用实参原文。规则镜像 `evidence/parsers/ev-p2-initbase_scripts.py`。这段逻辑原写在测试文件内，按「超长文件新增逻辑落子模块」抽出共享；`#![allow(dead_code)]` 是必需的——`mod common;` 被 180 个测试件包含，逐件都会看到这两个子模块。
- 两个子模块都不入行为面：只读、只消费已公开的 `NATIVE_TABLE`／`TickExecCore` API 与语料文本。

### B. `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`（行尾保持 CRLF；59 行差）

两处「拿当下未取证 native 当拒面样板」的硬编码改 `common::native_ledger::pick_unsupported()` 动态取样：

| 位置 | 旧硬编码 | 新断言 |
|---|---|---|
| §5 `unsupported_natives_fail_structured` | `GetAttacker` 空参拒、锚＝`fn_va` | 取样名 `err.name` 同名；`err.anchor`＝取样锚＝`NATIVE_TABLE` 的 `fn_va`（三方一致） |
| §11 `initbase_four_family_containers` 尾 | `ForceEnumAllies` `anchor≠0` | 取样名 `err.name` 同名、`anchor≠0`（表内 fn 在档＝结构化拒非静默） |

- 全表清零：`None` 臂 `eprintln!("skip-with-reason: …")` 早退并写明「本测哪条臂未覆盖」——套件既有惯例（同 `blp_jpeg4_e0305.rs`／`entity_render_e0235.rs` 等的语料缺席 skip）；该测其余断言照跑，不整测空转。
- 测试 5 文档补样板退役链（CaptainAtGoal→FirstOfGroup→DestroyTimer→UnitDamageTarget→GetAttacker／ForceEnumAllies），说明「当下未取证」是台账属性不是名的属性。
- 同型硬编码其余零处（判定见上「查库结论」）。

### C. `crates/war3/tests/world_entry_script_e0231.rs`（LF；+627/−87）

**C1. main 出口重锚**（冒烟测「main 出口重锚」注，文件 738–846 行）

- 被作废读法：`VmError::NativeUnsupported { name: "Preload", anchor: 0x6f1f_2020 }`（`941bb0f0` 引入；R80 `22f6196b` E-0328 M5 入桥后不再停）。
- 新锚＝`script_run_named("main")` 至完成码 `EXIT_COMPLETED`（＝1），**附带现场机械前提**，四项依据逐条写在代码注内：
  1. E-0269 §1 点火链——melee 武装在 main 内同步完成（main 尾 `InitCustomTriggers`→`RunInitializationTriggers`→`ConditionalTriggerExecute`→`TriggerEvaluate`→`TriggerExecute`→动作环八链）；
  2. E-0269 §4 消费桥——新触发器根 kind∈{2,6}＝AND 折算，零条件＝true ⇒ `if` 放行；
  3. E-0269 §9①——「Booty main 全程码 1」成立的**条件**＝八链 native 全臂；测试以「main 同步路径闭包 ∪ 八链闭包（自语料机械展开）× 桥级当下 TableUnsupported 名集」零交集现场核，非空即在此处红并点名缺口（出口断言不至盲红）。当下读数：42／63／40／交集 0；
  4. 取径——本车道零会话域注入：E-0245 §3 槽状态缺省 EMPTY、E-0269 增补段 `IsPlayerObserver` 缺省 false ⇒ 资源/AI/胜负注册等条件支不走。
- 动作环根名自语料接线取（`InitTrig_Melee_Initialization` 的 `function X` 引用边＝`Trig_Melee_Initialization_Actions`，E-0269 §1）。
- `dispatched`（读数 5929）与 `return_value`（读数 `Some(0)`）**不入锚**：`dispatched` 是 op 预算对账面（main 调用局部取指计数，含全部嵌套 JASS 帧动态路径、不含 0x15 尾重入环），无证据契约可机械推出，只 `eprintln` 入记录。

**C2. 四族容器钉值逐项判依据**（847–1038 行；旧钉在 12a61a17 的 746–800 行）

| 旧钉（12a61a17） | 判 | 现锚与依据 |
|---|---|---|
| `alliance_mask(13,0)==0x1FFF` | 值保留、依据改注 | `(1<<中立敌对)｜((1<<bj_MAX_PLAYERS)−1)`；常量自语料取；E-0245 §2（ConfigureNeutralVictim 语料与生效档逐字同） |
| 玩家 i→NV 掩码 0（i∈0..12） | 同上 | 清位支惰建后掩码 0；E-0245 §2 |
| `alliance_mask(12,0)==0x2000` | 同上 | `1<<NV`；E-0245 §2 |
| `alliances_len()==14` | 同上 | `bj_MAX_PLAYERS+2`；E-0245 §2 惰建 |
| `player_state(13,7)==Some(0)` | 同上 | NV／`ConvertPlayerState(7)` 自语料取；E-0245 §6（<0x1a 门、∉{0xf,0x10}、∉{1,2}） |
| `filterfuncs().len()==6`（注「源 7，第七被编译器丢弃」） | 值保留、依据改注 | ＝`InitBlizzardGlobals` 顶层 `Filter` 调用处数（语料机械数＝6）。旧注只对生效档成立（War3Patch blizzard.j 7 处）；本车道 war3.mpq 被覆盖份恰 6 处且 `LivingPlayerUnitsOfTypeIdFilter` 无定义。E-0245 §7 每调一句柄 |
| `forces().len()==17` | 同上 | `bj_MAX_PLAYER_SLOTS+1`；E-0245 §5 |
| 槽 i 掩码 `1<<i`（i∈0..16） | 同上 | `FUN_6f209e10` `mask｜1<<(玩家槽&31)`；E-0245 §5 |
| ALL_PLAYERS 掩码 0（注「实测钉值」） | 值保留、依据改注 | 由 E-0245 §3（槽状态零注入全 EMPTY）／§5（`ForceEnumPlayers` 门 `[player+0x270]≠0`）推出，不再是实测 |
| `rects().len()==2`（注「实测」） | 值保留、依据改注 | ＝main 非条件路径顶层 `Rect` 调用处数（语料机械数＝2）；E-0245 §4 |
| `tech_max_allowed(0,'Rhrt')==None`（注「科技域无写方」） | **撤** | 依赖旧停点：停点之后 `InitSummonableCaps`／`MeleeStartingHeroLimit` 已写科技域。且本车道语料对 `'Rhrt'` 零引用，钉它不证明任何事。重钉见下 |
| （新）`'uske'`、`'HERO'` 上限 | **重钉** | 两环的 `SetPlayerTechMaxAllowed` 实参自语料抽取（`bj_MAX_SKELETONS`＝25、`bj_MELEE_HERO_LIMIT`＝3），槽 0..bj_MAX_PLAYERS；E-0245 §6 GetOrAdd＋`[记录+0x18]` |
| 槽位/速度/版本三读侧 `None` | 值保留、依据补证 | main 同步闭包与八链闭包均不含 `SetAllItemTypeSlots`／`SetAllUnitTypeSlots`／`SetGameSpeed`（语料机械核）＋E-0245 §8 两读侧只读 |
| `slot_states.len()==0` | 同上 | E-0245 §3 显式输入面零注入 |

- 另加一条域守卫：八链非条件路径的顶层语句里，联盟/玩家状态/Filter/Force/Rect/槽位/速度族的写 native 零调用处（语料机械核）——上表各项「main 完成后值不变」据此成立；条件支由 E-0245 §3 缺省 EMPTY 判不走。

**C3. 旧停点之后首次可达的段**（1039–1286 行；全部「证据×语料」推出，零实读抄值）

| 段 | 断言 | 依据 |
|---|---|---|
| ① Preload 族 | `requests`＝`MeleeStartingUnits` 顶层 `Preload(…)` 实参序（11 条）；`rejected==0`；`timeout_ms==Some(t×1000 向零截断)`，t 自 `PreloadEnd` 行取（0.5）；refresh/gen 三域缺省；闭包不含 `PreloadStart`／`EndEx`／`Refresh`／`Gen*` | E-0328 §5.3／M5／消费注记一增补一第 2·3 条（`mulss 1000.0f`→`__ftoui3`、单槽 `[mgr+0x10]`） |
| ② 昼夜格 | `GetFloatGameState(GAME_STATE_TIME_OF_DAY)==bj_MELEE_STARTING_TOD`（8.0） | E-0253 §9 #1（格选址＋float setter）；E-0269 §1 八链 |
| ③ TRAIN_FINISH 注册 | 键 `0x80200+ConvertPlayerUnitEvent(34)` 下互异触发器数＝bj_MAX_PLAYERS | E-0269 §8（Trained 键 0x80222）／§1；`MeleeGrantHeroItems` 语料环 |
| ④ Melee 触发器 | 零条件、单动作；`[+0x58]`／`[+0x5c]` 两计数 0、`[+0x74]`＝1；journal `ReentrantDrain` 列表＝`[1]` | E-0269 §1／§3（fire 站才 ++）／§4（零条件 AND 折算 true）／§9⑤ |
| ⑤ 族1 挂载 | journal `Family1Armed`（到期位型, 周期位）集合＝main 途经函数顶层 `TimerStart` 实参多重集（`DetectGameStarted` 0.01 与 `MeleeInitVictoryDefeat` 2.0，均非周期） | E-0231 事实J/K；E-0269 §1 八链 |
| ⑥ 世界单位集 | main 后单位数＝main 前基数＋`CreateAllUnits` 非条件路径建单位调用处数（59）；八链非条件路径零建/删单位调用 | E-0253 §3／§9 #6；E-0269 §9⑥(f)（与 E-0253 U-B6 doo 对拍 59/75 同源） |
| ⑦ `bj_isSinglePlayer` | 0 | `InitBlizzardGlobals` 计数环×E-0245 §3（槽状态全 EMPTY） |

**C4. bin 测 `bin_script_lane_double_run`**：针 `script main: stop Preload @ 0x6f1f2020` → `script main: ok code=1`；`ret=` 与派发数非证据契约量不入针；文档同步。双跑逐字节相等钉值沿守。

### D. 证据档（仅文末追加，事实正文零改）

- `docs/evidence/e0269.md` 文末：认领块＋消费注记。
- `docs/evidence/e0328.md` 文末：消费注记。

## 未决项

1. **`GetPlayerTechMaxAllowed` 0x6f1e41c0 缺记录返回值未证**（E-0253 §9 #4「核未逐沿留」）。
   - 影响：本车道语料 `MeleeStartingHeroLimit` 环尾 12×`ReducePlayerTechMaxAllowed(Player(i), 英雄类型 tech, 1)`（'Hamg'/'Hmkg'/'Hpal'/'Obla'/'Ofar'/'Otch'/'Edem'/'Ekee'/'Emoo'/'Udea'/'Udre'/'Ulic'，i∈0..11）的落点**不入锚**。该 BJ 的 JASS 条件是 `oldMax < 0 or oldMax > limit` 才 `SetPlayerTechMaxAllowed(tech, limit)`，`oldMax` 即此读。
   - 所需输入：玩家句柄 `Player(i)`（解析门过）＋该玩家**无 per-tech 记录**的上述 techId（main 内首次 `Reduce` 之前零 `SetPlayerTechMaxAllowed` 于该 tech）。
   - 所需输出：0x6f1e41c0 的返回——`FUN_6f2486e0(tech)` 记录读在未命中时的值，与 `FUN_6f6ad2e0` 全局上限的 `min` 折叠结果。返回 0 ⇒ 条件不成立、不写（产品现状＝`tick_exec.rs` 模块头「miss 0，全局上限折叠沿留」）；返回负值或 >1 ⇒ 写入上限 1。两种原版行为对应科技域终态完全不同，现有证据分不开。
   - 本窗处置：不写猜测、不改实现、不投 job；仅登记。旧钉 `'Rhrt'==None` 已撤（见 C2）。
2. **E-0245 §6 验收向量与本车道语料不同源**（观察，非缺陷裁决）：E-0245 §1 语料闭包登记的是 War3Patch 生效档（common.j `9cb04da1…`／blizzard.j `d290865b…`），其 `InitSummonableCaps` 验收（`'Rhrt'` 已研究判定→`'hrtt'`/`'otbk'`=0）与 Filter「源 7」注都只对生效档成立；而 world_entry 脚本车道（本测 `LaneStore`、bin `BinScriptStore`）取的是 war3.mpq 被覆盖份（chain_hash `0x7f53_602d`；E-0211「生效覆盖序勘正」在档）。native 契约逐名成立、与语料版本无关，但**调用序列**两档不同。车道取源属 `crates/war3/src/` 与 `war3_game` 入口面，不在本窗文件面——留给车道/入口的属主判是否改取生效序；在此之前本测的期望一律按本车道语料机械展开（已在测试内注明）。
3. **`dispatched`／`return_value` 非证据契约量**：仅记录读数 5929／`Some(0)`，不入锚、不登记取证需求。
4. **过程留痕（本窗自错，均被测试内机械核当场打回，未入码）**：①先写「main 仅一处族1 挂载」——语料实数 2（漏 `DetectGameStarted`），改为对全部可达顶层 `TimerStart` 位点的多重集等式；②先写「世界单位零新增／`CreateAllUnits` 两函数体空」——系本窗临时脚本显示正则把 `CreateNeutral*` 行折叠所致，语料实有 59 处 `CreateUnit`，改为「基数＋机械数出的调用处数」；③`dispatched` 静态直线计数想法作废（该量含嵌套帧动态路径）。


## 验证结果

全部为主目录直跑的实际输出；日志 `.local/green-world-entry-20261203/formal-*.log`。工具链前置真身目录（rustc 1.100.0），`CARGO_HOME`／`RUSTUP_HOME` 显式导出。

**基线口径**：开工基 `12a61a17`。期间他窗入库 R101 `a0ea9960`（21:51，`render/atlas.rs`／`render/frameui/{text,widgets}.rs`／`tests/menu_lan_e0325.rs`——与本窗文件面零交集）与 DOC-W 四批（仅文档）。正式数跑在 `d5ab2fc9`＋本窗改动上（`crates/` 已含 R101）；此后至收班 HEAD `dbf39e2f` 的提交（`d61b5a42`／`dbf39e2f`）只动文档与任务记录，`crates/` 与正式数时逐字节同（`git diff --stat d5ab2fc9 dbf39e2f -- crates/` 空）。DOC-W 批D `d61b5a42` 落在 `ps1 test` 与 no-fail-fast 两轮之间，只动 `docs/EVIDENCE.md`／`docs/TRACKS.md`；`evidence_index_format` 两轮均 5/0。正式数开跑前核 `git status`：他窗无在途 `crates/` 改动，未用隔离树。

| 命令 | 结果 |
|---|---|
| 定向：`cargo test --workspace --test world_entry_script_e0231 --test jass_tick_exec_e0211_e0231 --no-fail-fast` | EXIT=0；`world_entry_script_e0231` 8/0、`jass_tick_exec_e0211_e0231` 18/0（测试内读数：闭包 42／63、台账 40、交集 0；`dispatched=5929 return_value=Some(0)`） |
| 单文件 `rustfmt --check --edition 2021` | 五文件全净：`common/jass_corpus.rs`、`common/native_ledger.rs`、`common/mod.rs`、`world_entry_script_e0231.rs`、`jass_tick_exec_e0211_e0231.rs`（盘面保持纯 CRLF） |
| `cargo check --workspace --all-targets` | EXIT=0（Finished 5.69s）。本窗文件零新增告警；在场的既有告警＝`jass_tick_exec_e0211_e0231.rs` 262/287 两个未用变量（基线即有）、`common/mod.rs` 的 `sha256` 在 `model_hole_audit` 件未用（基线即有，行号因头部加文档行由 4 移到 11） |
| `cargo test --workspace --lib` | EXIT=0；**886 passed／0 failed**（31.65s）。首发一次被 LNK1104 打断（lib 测试 exe 链接期拒开，非测试失败），重试首轮即过 |
| `./war3rs.ps1 test` | **EXIT=101**（如预期）。196 块即停：2561 过／1 败；首个红＝`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（WARP 基线，`menu_panel_alpha_fix_e0307.rs:625:9`，「既有可见件 part#13 像素数应对齐 E-0307 事实⑤基线」left 4331／right 4446）——不在本窗面。零 LNK1104 |
| `cargo test --workspace --no-fail-fast` | EXIT=101；**357 块 3796 过／1 败／0 ignored**，唯一红＝同上 WARP 一处。本窗相关：`world_entry_script_e0231` 8/0、`jass_tick_exec_e0211_e0231` 18/0、`native_coverage_audit_e0211` 14/0、`evidence_index_format` 5/0。零 LNK1104 |
| `./war3rs.ps1 build` | **EXIT=0**（Finished release 48.54s） |

- **验收来源核对**：任务书「修后 `cargo test --workspace --no-fail-fast` 的红面只剩 `menu_panel_alpha_fix_e0307` 一处」——成立。
- 构建现象：测试件预热 `cargo test --workspace --no-run` 59 轮收敛（22:30:58–22:33:02，LNK1104 名单递减型），其后正式两轮零链接失败。
- 未跑：他机/运行期验证（本窗零 War3.exe 启动，测试面无此需求）。
- 不宣称：本窗只重锚测试面，未对任何 native 行为做还原；「八链全臂使 main 至完成码 1」是测试内机械前提的当下读数，台账变动时该前提先于出口断言变红。
