# W8 写码窗任务记录：JASS 执行桥/真实地图引导/运行期事件兼容（2026-11-18）

窗口：写码窗（任务令 2026-11-18）。独立 worktree `../war3rs-w8`（detached）
+testdata Junction+独立 `CARGO_TARGET_DIR=D:/code/GameCode/w8-target`。
**零新 REA job**（写码窗纪律）；零原版启动/attach/视觉识别。

## 1. 目标与范围

- 目标：从「地图 main 完成」推进到初始化后事件可运行；维护 native 语义
  覆盖、地图停点与自然输入供给清单。
- 范围：脚本 VM/桥、回调上下文、native 包装、脚本事件消费面。不修改
  菜单/移动算法/经济状态机/战斗核心/音频设备后端/AI 引擎。

## 2. 本轮落码（全部消费既有证据）

| 项 | 证据 | 代码位置 |
|---|---|---|
| `NewSoundEnvironment` 记录臂（无门无返回，两调用薄包装） | E-0269 §7 | `tick_exec.rs` 臂+`sound_environment` 字段/读面 |
| `GetAIDifficulty` 臂（解析→null→0；`[player+0x26c]` dword） | E-0253 §6 | `tick_exec.rs` 臂+`MapHostState.ai_difficulties` |
| `ctx_slot11` 读面 accessor（ForForce 观察） | E-0269 增补段补记九 | `tick_exec.rs` |
| `WorldEntryChain::script_symbols()`（串 id→文本解析） | E-0269 §7 环境串 | `world_entry.rs` |
| 自然入口零注入面（`melee_chain_after_main_with(inject=false)`） | 会话域写方沿留（E-0245 未决④） | tests/world_formation_melee_e0253 |
| ForGroup 回调边界补测（销毁/嵌套/无效句柄/槽恢复） | E-0269 §5 快照收集+门 miss 静默 | tests/jass_enum_rng_e0269 |

### 2.1 Lost Temple 停点解除

- E-0269 §7 定谳 `NewSoundEnvironment 0x6f1f15b0`=两调用薄包装
  （`FUN_6f0516f0` 串访问+`FUN_6f33afa0` 声音环境施加域），**无门无返回**。
- 落码前：LT main 结构化停 `NativeUnsupported`（E-0253 注记二钉值）。
- 落码后：**main 完成码 1**；世界单位 121（CreateAllUnits 109+StartingUnits
  双槽 12）；doo 113=4 sloc+109 对拍过；环境串经 symtab 解析回 `"Default"`；
  再调 `NewSoundEnvironment` 不增声音对象（声音创建面另属 SetAmbient 链）。
- 声音环境深体（混合/混响）=audio 域沿留（E-0182），本臂只承载记录面。

### 2.2 审计台账

`melee_closure_audit_e0269`（116 名）：
- 刀前（w5 终态）90/26/0 → 本窗 `GetAIDifficulty` 落码后 **91/25/0**。
- `NotInTable=0` 断言维持（注册面零缺陷）。
- 剩余 25 名 TableUnsupported 与领域归属见 §5 交接清单。

### 2.3 自然入口 vs 测试注入（分别验收）

- **注入面**（`inject=true`）：slot_states 0/1=PLAYING、races 0=1/1=2、
  version=1（E-0245 注入先例）→ Booty 59+12=71 / Plunder 87 / LT 121。
- **自然面**（`inject=false`）：全宿主初值→ main 仍完成码 1，但
  MeleeStartingUnits 的 PLAYING 门不命中 → Booty 59（只 CreateAllUnits）。
  **这不是失败**：它机械钉住会话域供给缺口；不得用默认值伪装正式入口。
- 版本：`VersionGet` 静态镜像 -1（0xffffffff），与注入 1 同走 V1 分支
  （E-0253 §7）。

### 2.4 回调边界（审计+补测，未改语义）

- 回调内 `DestroyGroup(外层组)`：计划成员=快照收集（FUN_6f275d90）在
  ForGroup native 时已拷贝 → 迭代不中断（测试钉两成员全跑）。
- 嵌套 ForGroup：计划入队尾，外层计划排空后由宿主循环续排
  （`drive_forgroup`）。**引擎 native 内同步驱动嵌套**，本产品因回调需要
  宿主 program 帧、VM 不可重入而延后——嵌套回调相对外层回调余下语句的
  时序差异=沿留注记（需 VM 重入设计，不属本轮）。
- 无效组/force 句柄：门 miss 一律静默（FUN_6f1cfb10/6f1cf750），不压槽、
  不建计划、不 panic；空组成员计划 members=0。
- 槽恢复：`drive_forgroup` 逐成员压槽 10/弹；排空后 None；
  `drive_forforce` 槽 11 同形（accessor 补齐，供观察）。

## 3. 未改动的既有面（避免越界）

- tick_exec 分派大 match 未做机械拆分（责任分组重构会触碰共享桥，
  另刀处理；本轮只做定点增量）。
- 非空 boolexpr filter 维持结构化拒（E-0211 P② 沿留）。
- 空间枚举维持世界单位集线性扫描（集合语义等价面注记；CProximityMap
  深体=E-0269 未决②）。
- AI/物品/blight/订单/对话框/文本显示域 native 维持「表内在档、实现体未
  转录」的 catch-all 结构化拒（禁静默纪律正向面）。

## 4. 验证（只记本轮实际结果）

- `cargo check -p war3`：过（4 条既有命名警告）。
- 专项（最终树复跑）：world_formation_melee_e0253 4/4；world_read_units_e0253
  5/5；melee_world_units_e0253 3/3；jass_enum_rng_e0269 19/19；
  melee_closure_audit_e0269 1/1（91/25/0）；evidence_index_format 5/5。
- 全量 `./war3rs.ps1 test`（隔离 target）：**255 套件 2480 过 0 红，EXIT=0**。
- `./war3rs.ps1 build`（workspace --release，隔离 target）：
  **Finished release，EXIT=0**（1m55s，仅 4 条既有命名警告）。

## 5. 取证交接清单（独立取证窗）

### A. 自然输入供给（正式入口缺口，最高优先）

1. **slot state `[player+0x270]` 写方**（E-0245 未决④=会话/大厅域）：
   形成原版开局 PLAYING 写入链，才能让 StartingUnits 在正式入口自然命中。
2. **race `[player+0x260]` 写方**：会话装载/世界启动编排
   （FUN_6f1c7fe0=E-0209 域）→与玩家表 race pref 的映射。
3. **version `[0x6fb592f0]` 运行期写方**：静态 -1 之外的真实值来源。
4. **observer 状态**：InitVictoryDefeat else 支 IsPlayerObserver 读面
   依赖的会话域数据。
5. **RNG 初始种子**（E-0269 未决⑤）：全局单例 *0x6fbc5fb0 初始化链。

### B. 枚举/回调面

6. **boolexpr vt+0x78 求值体**（E-0211 P②）：解锁非空 filter 的
   GroupEnum*/ForceEnum*。
7. **ForGroup 早退面张力**：E-0269 §5 记「callback 返 0 即 break」与
   跳板 FUN_6f2123d0 恒返 1 的关系需定谳（用户回调返回值→枚举中断？）。
8. **嵌套 ForGroup 同步时序**：引擎 native 内同步驱动的帧栈形（决定
   嵌套回调与宿主排空模型的差距是否可补）。
9. **CProximityMap 深体/枚举顺序**（E-0269 未决②）：空间枚举顺序与
   类型过滤 [代理+0x44] 语义。

### C. 25 名 TableUnsupported 领域归属

10. **AI 域**：StartMeleeAI/RecycleGuardPosition/CachePlayerHeroData
    （E-0253 未决⑰）；GetTournamentFinishNowRule/
    GetTournamentFinishSoonTimeRemaining 两条在 E-0211 属 AI 块空桩
    （0x6f70a0c0）——需先定谳注册体语义再谈实现。
11. **Blight/地形**：SetBlightLoc→FUN_6f472160 实参形（未决⑪）；
    CreateBlightedGoldmine 的内部单位类型与四 CC 能力键定值。
12. **订单**：IssueTargetOrder→FUN_6f1e96c0 订单下发核（未决⑬/E-0210）；
    FUN_6f1f1900 串→order-id 表形（未决⑲）。
13. **物品**：UnitAddItemById CItem 创建/门/位域（未决⑱）。
14. **TimerDialog UI**：TimerDialogDisplay/TimerDialogSetRealTimeRemaining
    （未决⑫ timer/timerdialog 解析器+UI 域）。
15. **Dialog/文本显示**：DialogCreate/DialogSetMessage/DialogAddButton/
    DialogAddQuitButton/DialogDisplay/GetLocalizedHotkey/
    DisplayTimedTextToPlayer/DisplayTimedTextFromPlayer——胜负 UI 族
    （E-0266 只证 blizzard.j 用法，引擎体未逐）。
16. **胜负/统计读**：GetPlayerStructureCount/GetPlayerTypedUnitCount/
    CripplePlayer/IsNoVictoryCheat/IsNoDefeatCheat/GetTournamentScore——
    E-0266 只证 blizzard.j 条件面，引擎体未逐。

### D. 其他已在库未决（不属本轮但影响后续）

17. GetKillingUnit killer 解析尾调（E-0269 补记七：evt+0x2c/0x30 击杀源对
    填充锚 E-0240，尾调体未逐）。
18. IsUnitType 特殊臂剩余（E-0269f 十五体批已消费部分；hero/structure
    分类面之外的组合需补）。
19. E-0182 audio 深体五点（混音/环境施加域），本轮只落记录面。
