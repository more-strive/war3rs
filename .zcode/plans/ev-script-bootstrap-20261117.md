# ev-script-bootstrap 2026-11-17（game_client 实际地图入口 JASS 执行链接线·断口消除刀）

## 目标

消除「game_client 只做 JASS 扫描门而 war3_game 另有执行车道」的断口：实际地图入口
（game_client `--map`）采用既有三文件装载/编译/引导/GameTick 执行接口，并如实暴露
脚本失败（缺文件/编译失败/init/config/main 非完成=显式失败或结构化受阻，禁「正常
退出即启动成功」）。纯消费零新 REA job。

## 归属（用户令）

- **本窗可写**：`crates/war3/src/bin/game_client/main.rs`、新增同目录
  `script_bootstrap.rs` 等专属模块、`crates/war3/tests/game_client_script.rs`（新）、
  本任务档；`tests/game_client_entry.rs` 受行为变更波及的断言面（①⑤⑥——旧
  「exit 0+全链」预期随假开局红线废除而失效，属本刀直接波及面）。
- **不可写**：menu.rs、compiler/VM/tick_exec/world_entry 核心、war3_game.rs（A 窗
  null 修复/码 6 停点不归本窗；不得将码 6 改为成功、不得跳过失败 native 继续）。
- 菜单到世界生命周期、单位/战斗/场景整合归 G，不在本窗越界。

## 证据契约（消费面清单，全在库；登记 ID 即引用不复制事实）

| 消费面 | 证据 ID | 产品承载 |
|---|---|---|
| 三文件编译单元+装载序+`scripts\` 回落+哈希链 | E-0211 增补J3（FUN_6f1ef8b0/6f1efac0/FUN_6f1f0910） | `script_runtime::boot::load_script_unit` |
| 第三脚本名构造（sidecar 优先→war3map.j 回落） | E-0211 J3+E-0212 未决⑦闭合（FUN_6f76e2d0） | `boot::resolve_script_name` |
| config@装载核（run_init=1，`<init>` 先行各 300000，EAX==1 过站） | E-0211 J3 §5（FUN_6f1e99f0@0x6f1c61fb） | `WorldEntryChain::script_boot_config` |
| main@世界启动（run_init=0） | E-0211 J3 §5（FUN_6f1ef710；唯一 caller=FUN_6f1c7fe0 世界启动编排本体，e0063 调用点 0x28505b 在启动体 SetScreen 后） | `WorldEntryChain::script_run_main` |
| 编译器（三源串行+symref 侧表） | E-0211 增补K/J1 | `script_runtime/compiler.rs`（bin `#[path]` 双编译，war3_game 既有口径） |
| 车道安装+GameTick 真执行链 | E-0231 刀14+事实G/J/K+E-0211 增补P/Q | `install_script_lane`+FrameDriver 帧泵 |
| 开档键降序=查找优先序 Patch(8)>Local(3)>X(1)>war3(0) | E-0044+E-0003（ARCHIVE_OPEN_TABLE 开档序） | `ChainScriptStore`（开档后反转） |
| 生效清单胜者：Scripts\common.j=War3Patch 166,690B、Scripts\Blizzard.j=War3Patch 451,847B（war3.mpq 份 113,082/296,643B 被覆盖非生效） | E-0130 生效清单 | 单元来源钉值 |
| 地图档=嵌套挂载面（嵌套档覆盖基档版）→链首 | E-0098（268/293 嵌套挂载；A3 war3map 前缀挂载） | `ChainScriptStore.read` 地图档先 |
| config 至完成（码 1）/main 停点域 | E-0211 增补T/U/V/W/X/Y+E-0245+E-0211k6（K⑥ NodeNull 未决=码 1 前置） | 验收钉值 |

**勘正（本刀核证据后改源）**：war3_game `--script --corpus` 旧路径只开 war3.mpq——
其 common.j/blizzard.j=被覆盖份（E-0130 胜者=War3Patch）；按任务令「先核证据，不直接
复制不正确来源」，game_client 引导 store 按生效覆盖序读链（War3Patch 胜者字节级钉值
入测试）。

## 实现范围

1. `script_bootstrap.rs`（新）：`ChainScriptStore`（地图档链首+安装根四档键降序+
   读面 trace 审计）+`ScriptStore` trait（测试注入面）+`load_and_compile_unit`
   （解析→单元→UTF-8→编译）+`install_and_boot_config`（车道+config，含 init 摘要
   如实收集不设门=引擎形）+`run_main_at_world_start`（完成码==1 判定；非完成=
   `MainOutcome::Blocked`）+`BootstrapFailure` 七变体全显式（NameResolution/
   UnitLoad 三门/NotUtf8/Compile/LaneInstall/LaneMissing/ConfigNonCompletion）。
2. `main.rs` 接线：装载核期站（**begin_world 之前**——config@0x6f1c61fb 时序）
   `SCRIPT-UNIT/SCRIPT-COMPILE/SCRIPT-CONFIG` 逐站结构化行；世界启动期站
   （**begin_world 之后、开跑站/帧循环之前**）`SCRIPT-MAIN(-BLOCKED)` 行；失败/
   受阻=`EXIT_SCRIPT=8`+不开跑站+不进帧循环；`--timer-clock ts`（war3_game 同款
   供给策略声明：+0x48 值源=帧 ts 算术秒，写方未证=E-0231 未决⑧显式输入）+
   ClientHost `timer_gate_38/timer_refresh_048` 供给（GameTick 车道驱动面补齐）。
3. `tests/game_client_script.rs`（新，6 测）：Booty Bay 生效链钉值（来源=
   War3Patch:166690/451847+map:21075；chain_hash=0x8dca80b4 产品推演钉值；words=
   69592 symbols=3392 notes=1002 decls=1160）；最小脚本由入口引导并在 GameTick
   触发动作（config 完成+main 完成（arming 真执行）+到期帧族1 fire→分发站→动作环
   +hits=1 读回——**非 lane=installed 断言**）；失败面三测（第三缺失门/编译失败/
   config 非完成 SetTimeOfDay 结构化停）；bin 级 Booty Bay 受阻不假开局（码 8+
   生效链行+无 GATE-OPENED/PRESENTED/EXITED/SUMMARY）。
4. `tests/game_client_entry.rs` 波及更新：①→`headless_map_phase_blocks_at_main_
   stop_no_fake_start`（受阻停点+码 8+生效链行+假开局红线反向断言）；⑤⑥→输入
   采集/配对语义 e2e 悬置注记（帧循环不进）+受阻断行钉值（复活=K⑥ null 修复后
   main 可完成）；④②③⑦ 不变仍绿。

## 验收输入/预期（机械可复核）

| 输入 | 预期 |
|---|---|
| Booty Bay 真档 × 生效覆盖链（E-0130 胜者） | 三文件载入；common=War3Patch.mpq:166690 blizzard=War3Patch.mpq:451847 third=map:21075；chain_hash=0x8dca80b4；config=ok code=1（init 1/1） |
| Booty Bay bin `--headless --map` | SCRIPT-UNIT/COMPILE/CONFIG 逐站行+WORLD-STARTED+SCRIPT-MAIN-BLOCKED detail=exit code=6 (uninit-slot-gate)+**码 8**；无 GATE-OPENED/PRESENTED/EXITED/SUMMARY（不假开局） |
| 最小脚本（CreateTrigger/TriggerAddAction/TriggerRegisterTimerEvent，全构造=体级证据） | 由入口引导（同一 load_and_compile_unit→install_and_boot_config→begin_world→run_main_at_world_start）→main 完成→ts=25 帧（now=0.025≥due=0.02）族1 fire→actions_run≥1→hits=1 读回 |
| 第三缺失/common 缺失/编译失败/config 未支持 native | 各结构化变体如实（ThirdMissing/Compile/ConfigNonCompletion 带 init 摘要+停点 native 名）——不继续、不静默 |
| 当前停点与 A 窗边界 | main 停点=码 6 uninit-slot 压栈门（K⑥ NodeNull 注入方未决，e0211k6）如实报告为受阻——不改成功、不跳失败 native；null 修复落库后按新最远点更新测试真实预期 |

## 未决项（本窗不闭，登记归属）

- R-SB-1：~~Booty Bay 生效链 main 码 6 停点=K⑥~~ **已闭（2026-11-17 K⑥ null 域
  消费刀）**：compiler null 发射 b=2 落库→main 至完成码 1（Booty Bay/Plunder Isle
  bin 钉值实测）；本窗测试期望已按新真实推进更新（game_client_script 7/7 含
  第二 melee 图测）。
- R-SB-2：`--timer-clock ts` 的 +0x48 值源写方未证（E-0231 未决⑧）——供给策略=
  显式声明非引擎语义断言；真值源证据到位后替换。
- R-SB-3：地图档 vs 安装档同名覆盖的相对键值（E-0098 嵌套覆盖面已证「嵌套覆盖基
  档」，档级插入键全序未逐）——语料四档+地图名集不相交，行为无歧义；全序证据到
  位后如需调整仅动 `ChainScriptStore` 一处。
- R-SB-4：脚本受阻后 war3_game `--script` 旧路径仍为被覆盖份来源（war3_game 不归
  本窗）——其 e2e 钉值（words=45226…）与生效链钉值（words=69592…）并存非矛盾，
  统一归其归属窗收口。
- R-SB-5：~~game_client_entry ⑤⑥ 输入采集/配对语义 bin 级 e2e 悬置~~ **已复活
  （2026-11-17 K⑥ null 域消费刀）**：main 完成→帧循环真进——⑤ 4 token 入队
  +pause_outbound=2（activate=open）；⑥ blocked 门入队 2·出站 0（门差=出站
  语义面）；① 改写全链 main 码 1+开跑站 GAME_STATE_PLAYING（不宣称可玩红线
  沿守）。

## 验证结果（实际输出回填）

- `cargo check -p war3 --all-targets`：零错零新警（余警均他窗既有面 getstr_e0246/
  jass_compiler_e0211 旧警）。
- `cargo test -p war3 --test game_client_script`：**6/6 绿**（--test-threads=1）。
- `cargo test -p war3 --test game_client_entry`：**7/7 绿**（含改写①⑤⑥+不变②③④⑦）。
- 邻域回归：world_entry_script_e0231 8/8+game_client_menu 4/4+game_client_menu_mouse
  7/7 全绿。
- 全量 `./war3rs.ps1 test`：**GATE-EXIT=0；233 套件 2245 过/0 挂**（首跑四套件挂=
  陈旧二进制竞速——行号/常量与现行源错位〔baseline_corpus_audit 报 LOOSE_FILES=36
  而现行源=33〕，touch 后单跑全绿：baseline_corpus_audit 1/1+game_host_chain 5/5+
  world_entities 6/6+render_e0135 8/8；复跑全量零挂）；rustfmt 触及四文件 clean。
- bin 实跑钉值（Booty Bay 生效链）：SCRIPT-UNIT common=War3Patch.mpq:166690
  blizzard=War3Patch.mpq:451847 third=map:21075 chain_hash=0x8dca80b4；SCRIPT-COMPILE
  words=69592 symbols=3392 notes=1002 native_decls=1160 type_decls=91；SCRIPT-CONFIG
  ok code=1 init=1/1；WORLD-STARTED；SCRIPT-MAIN-BLOCKED detail=exit code=6
  (uninit-slot-gate)；exit=8；无 GATE-OPENED/PRESENTED/EXITED/SUMMARY。
  **（上行为本窗收刀时点历史钉值；K⑥ null 域修复落库后 main 至完成码 1、受阻
  面废除——新钉值见 game_client_script 7/7 与任务档 dev-p2-lineA-k6null-20261117.md）**
