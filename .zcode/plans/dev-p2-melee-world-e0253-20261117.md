# 任务记录：E-0253 首批消费·世界成型刀（P2 写码班线B，2026-11-17）

写码窗（纯消费零新 job）。基=共享树（他窗在途：compiler.rs/stream_vm.rs=W1-A K⑥ 面、
world_runtime/unit_orders.rs 等线C 面、game_hud/backdrop+render/camview 线D/E 面——
不碰不代提交；验证=冻结树单变量：HEAD 7ffc3a12 + W1-A compiler.rs/stream_vm.rs 借用 +
本窗 tick_exec.rs/tests）。

## 认领块（先）

**E-0253 首批核心子集消费（世界成型）由本窗认领（2026-11-17）**——消费面=tick_exec.rs
native 桥（他窗零占用）+新 e2e 套件。撞面检查：grep 全 plans/TRACKS 无本窗刀面认领；
tick_exec.rs/stream_vm.rs 修改面经 git status 复核归属（stream_vm 在途=W1-A 注记面）。

## 消费范围（证据全在库）

- **E-0253 §3–§9 首批**：CreateUnitAtLoc 薄包装/Location{+0x24,+0x28}/GetLocationX/Y/
  GetPlayerStartLocation(+0x274)/GetStartLocationX·Y·Loc（i>0xb 门+[host+0xac+i*0x2c]）/
  GetPlayerState(值域门+÷10 对偶)/GetPlayerRace(+0x260 miss→1)/GetUnitTypeId(+0x30)/
  GetUnitLoc/GetUnitX·Y（E-0250 vt+0xb8）/GetOwningPlayer(vt+0xec)/GetResourceAmount
  (+0x6c)/RemoveUnit(记录形，写方⑨沿留)/UnitAddAbility(查重门)/UnitMakeAbilityPermanent
  (+0x38 计数)/GetLocalPlayer(+0x2a，⑮张力沿留注记)/IsMapFlagSet([host+0x30]+0x38)/
  SetCameraPosition·QuickPosition(写方沿留记录)/Preloader(E-0221 域沿留记录)/
  TriggerRegisterGameEvent(值域门=registry GameEvent 域已在表)/CreateTimerDialog(null timer
  收纳+E-0251 M1 注记)/TimerDialogSetTitle(写方沿留记录)/GetLocalizedString(miss→null 记录)/
  GetPlayerTechMaxAllowed(miss→0，min 折叠沿留注记)。
- **世界成型面**：CreateUnit 记录面升级=世界单位集（+removed 旗=RemoveUnit 承载；
  E-0250/E-0253 CUnit 域锚：位置提供者 +0x70/+0x74、类型 +0x30、owner vt+0xec）。
  **全量 world_entities::EntityStore 集成=登记沿留**（实体仓定义门依赖 objdb+E-0229 模型
  扩展=独立窗；E-0211 增补Y「世界实体域=另立面不混同」注记延续）。
- **沿留 Unsupported（禁静默）**：GroupEnumUnitsInRange/OfLoc+ForGroup+DestroyGroup
  （E-0253 未决③枚举核 FUN_6f211410/6f2110e0+vt+0x5c 槽族）+GetEnumUnit/IsUnitType/
  DistanceBetweenPoints/RemoveLocation（71 名闭包外=回调体未证）+Atan2/Cos/Sin（软浮点核
  沿留）+GetRandomReal 终值形⑦——Booty Bay melee 链新停点=GroupEnumUnitsInRange。

## 实证前提（本窗开工实测，冻结树 HEAD+W1-A K⑥ null 发射）

1. main 完成码 1——但 **TriggerEvaluate 对零条件 kind-0 新触发器返 false**
   （E-0211 M① 折算环：kind∉{2,6}→OR 折累空=0；CreateTrigger 产品缺省 kind_048=0
   =P③ kind↔ctor 写值映射未证沿守）⇒ ConditionalTriggerExecute 跳过 TriggerExecute，
   **melee 初始化触发器未武装**（main 码 1 为「真空完成」——melee 链不因 main 到达而执行）。
   裁决：不改 kind 缺省（P③ 域取证前置）；melee 动作体经 `script_run_named` 显式宿主推进
   直驱（run_named=既有宿主面）。登记=P③ 域未决新项。
2. 既有 world_entry_script 两测试钉值（码 6 停点）被 W1-A K⑥ 修复事实推翻——停点钉值
   更新归本窗（行为移面归 W1-A+本窗共担；任务注记）。

## 验收输入/预期（e2e：melee_world_units_e0253.rs）

- Booty Bay 三文件链 config 码 1（既有面）→ 显式输入注入（slot_states {0,1}=PLAYING(2)、
  races {0:1,1:2}=玩家表 RACE_PREF 对齐、version=1 TFT）→ begin_world → main=码 1。
- **世界单位钉值**：CreateAllUnits 后世界单位集=59（=war3map.j CreateUnit 调用数=units.doo
  非记录位 61−2 sloc）；样本钉值（六金矿 'ngol'×{(-7936,2432)…} owner=15 passive、
  SetResourceAmount 12500、被动建筑 'ngad'(-320,256)/'nmoo'(-256,-2240)）；**doo 对拍**：
  parse_units_doo_file 61 记录（2 sloc+59 单位）与脚本序 1:1（type/x/y/rotation==face）。
- **melee 动作体直驱**：TOD=8.0 落格（E-0248）→'HERO' 科技上限 ×12 →13 触发器+注册
  （GrantHeroItems）→金/木 ×10（5000/1500，slot_states 注入面）→ **GroupEnumUnitsInRange
  结构化停**（新停点钉值；③沿留如实在档）。
- 资源域对偶：GetPlayerState 读回 ÷10=500/150；开局位族钉值：GetStartLocationX(0)=-8384、
  GetPlayerStartLocation(Player(0))=0、Location/GetLocationX 往返。
- 桥级单元面：CreateUnitAtLoc null 面/UnitAddAbility 查重 false/MakePermanent 计数/
  RemoveUnit 旗/IsMapFlagSet/GetLocalPlayer/Race 门 miss→1。
- bin 面（world_entry_script 既有两钉值更新）：main 码 1+melee 未武装面+世界单位数。

## 未决项（消费发现登记）

U-B1 P③ 触发器 ctor kind(+0x48) 初始值未证→零条件 TriggerEvaluate=false→melee 未武装
（归 E-0211/P③ 域）；U-B2 枚举核 FUN_6f211410/6f2110e0（E-0253③）+跳板 6f2123d0④；
U-B3 软浮点 trig 三核（Atan2/Cos/Sin）+GetRandomReal 终值形（E-0253⑦）——melee 后半
（StartingUnits 人类/兽人支）解锁前置；U-B4 71 名闭包外回调体 natives（GetEnumUnit/
IsUnitType/DistanceBetweenPoints/RemoveLocation）；U-B5 [host+0x28]/[host+0x2a] 双 word
张力（E-0253⑮，沿引）；U-B6 全量 EntityStore 集成（objdb 定义门+E-0229 ScriptCall 源
扩展=独立窗）。

## 验证结果（终验回填 2026-11-17）

- 冻结树（HEAD 7ffc3a12+W1-A compiler.rs/stream_vm.rs 借用+本窗文件）：全量
  `cargo test -p war3` 全绿（终验轮输出见下）；本窗三测
  melee_world_units_e0253 3/3+world_entry_script 8/8。
- **实证勘定三则（e2e 钉值来源）**：
  1. PLAYER_SLOT_STATE_PLAYING=ConvertPlayerSlotState(**1**)（common.j 353..355
     ——消费前误记 2，注入面勘正）；
  2. war3mapUnits.doo rotation=**弧度**（270°→4.7123895=3π/2）且坐标 f32
     低精度差（9495.48 vs 脚本 9495.5）——doo 记录序≠脚本书写序（金矿六条
     按记录 id 排布）⇒ 对拍=集合口径 (type,x,y) 排序 1:1；
  3. 注册键=引擎 +0x80200 算术面（TRAIN_FINISH=34→0x80222 ×12+neutral hire
     SELL=269→0x9020d ×1+main stock SELL_ITEM ×1）。
- **生效覆盖序勘正消费面**：war3.mpq scriptslizzard.j（296,643B 被覆盖
  非生效份）含 Preload 模型带（Shoreline0.mdx 等 10 站）——非生效链 melee
  停点=Preload；**生效链（E-0130 War3Patch 451847B）无该带**。本窗 e2e=
  EffectiveStore（War3Patch 优先 lib 侧形）；world_entry_script 既有套件
  =war3mpq 链（历史锚 chain_hash 0x7f53602d 自洽保留，停点钉值随本刀更新）。
- 外科提交清单（本窗归属）：crates/war3/src/script_runtime/tick_exec.rs+
  crates/war3/tests/melee_world_units_e0253.rs+crates/war3/tests/
  world_entry_script_e0231.rs+docs/EVIDENCE.md（E-0253 行）+本 plan。
  compiler.rs/stream_vm.rs=W1-A 在途不碰；共享 tree 他窗 terrain/unit_orders
  在途红不代修——终验=冻结树单变量。

## 本轮授权收尾（2026-11-17）

上文冻结树记录为原开发窗历史验证；本轮基 30d9d810 重新格式化 tick_exec 与 melee 测试，统一验证结果以 closeout-three-windows-20261117.md 为准。world_entry_script_e0231.rs 已在 HEAD 中，无剩余差异，不重复提交。当前提交仅首批 native 桥与单位记录；main=1 仍不代表 melee 已武装或完整开局，U-B1..6 沿留。

本轮验收：`./war3rs.ps1 test` 2301 passed / 0 failed、`./war3rs.ps1 build` exit 0；B 专项 melee_world_units_e0253 3/3。
