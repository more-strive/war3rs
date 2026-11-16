# P2 最小真实对局闭环 · 阶段 1（WaitWorld→Live 记录流闭合）

认领（2026-11-16 P2 纵向窗；刀面=netcmd/chain 记录流事件分发 + world_entry 帧尾站路由 + 链级 Live 进入）。

## 目标

把「WaitWorld→Live」从**外部观测注入**改为**记录流驱动的引擎内转移**，并让 `FrameReport::session_phase` 在证据支持时进入 Live：

```
记录流（0x10 GameCreate → 0x1b GameStart → 0x1c GameReady）
  → FUN_6f3098d0 走查分发（跳表 0x6f30acd0，EDI=pump_flag?[env+0x610]:0）
  → 站体路由（join / state3+世界启动请求 / playing）
  → begin_world（FUN_6f1c5bb0 十三段终门）
  → 链级 Live 门（world_initialized ∧ ui_built ∧ [env+0x610]==1）
  → GameTick（时钟门 [env+0x278]≥PLAYING）
```

## 证据（全部在库；本窗取证班廿一 ao..aq = jobs e0231n/n2/n3）

- **走查体 FUN_6f3098d0**（e0231n3 raw `out-20261116084210-…-m5s5.json`，sha256 bdb7a2d1…；汇编逐段已存 `.zcode/tmp/walker-asm.txt` 1343 行）：
  - 记录 `{+8 data, +0xc len, +0x14 分发字节（≥0x40→0x32）, +0x15 泵旗}`；`EDI = pump_flag ? [env+0x610] : 0`；段 B 仅在 `EDI == [env+0x610]` 执行。
  - 0x10（CNetEventGameCreate）段 B：`[env+EDI*0x304+0x278] < 1` 门 → 0x6f83e290 解析 → tag `[env+0x2288] ∉ {0x4e4f4e45 "NONE", 0x4c4f4f50 "POOL"}`→[env+0x1c74]；解析标志位 `0x100`（`[EBP-0x94]`）置位 → **latch `[env+0x610]=1; EDI=1`**（0x6f309c07）。
  - 0x15（CNetEventGameJoin）段 B：同形状 `<1` 门 + FUN_6f30cd70→[env+0x1c74] + 同 0x100 latch。
  - 0x1b（CNetEventGameStart）段 B：`[env+EDI*0x304+0x278] == 1` 门 → FUN_6f3128d0/FUN_6f312930 + vt[env+0x618]+0x1c/vt[env+0xbe8]+0x1c + `[env+0x2270]` 支；`[env+0xbe0]==0 ∧ FUN_6f311b60()!=0` → 事件 (0x1b, 0x17ab|[env+0x1c74]?0x80000000) → FUN_6f2f3000（TempReplay 自启，体未建模）。
- **分发表 0x6f30acd0**（本地静态解析 Game.dll sha256 e04d1716…，32 项绝对地址，frame-1 索引）：全 0x31 帧→事件类名→宿主包装→回调；关键四行：0x10 CNetEventGameCreate→0x6f2f6f50/cb 0x6f3107d0（join full）；0x15 CNetEventGameJoin→0x6f2f71a0/cb 0x6f310870（join !full）；0x1b CNetEventGameStart→0x6f2f7a40/cb 0x6f310990（state 3）；0x1c CNetEventGameReady→0x6f2f7850/cb 0x6f310900（state 4 PLAYING）；0x1e/0x1f→FUN_6f310c80（回合计量，既有模型同源）；0x22→FUN_6f310e40（ParseError）。
- **包装体**（e0231n/n2 raw）：事件 `{vt,+4=0,+8=类键,+0xc=0}`，`+0x10=EDX=pump 槽`，kind=载荷首 dword（0x6f83e410 写入 +0x14）；解析失败→FUN_6f310e40 且不回调；回调后 FUN_6f30ada0 观察者分发。类键 0x4009007e（GameStart）/0x4009007f（GameReady）。
- **世界启动真输入**：类键 0x4009007e = E-0212 raw j / E-0229 在库事件键 → FUN_6f2848d0（路径门+8 文件双校验+SetScreen(1 Loading)+**FUN_6f1c5bb0 世界启动**）→ FUN_6f76e960 世界初始化。⇒ GameStart 记录=世界启动触发源（F3/开战事件的真实来源）。
- **时钟门**（e0231i raw 在库）：0x6f30ff55 `[ESI+0x278]`（slot 0 记录）≥4 开泵；0x6f30ff3a 终局冲刷读 `[env+[env+0x610]*0x304+0x278]`（本机槽）；0x6f30ffa6 自适应速度门 `[env+0x610]==0`；0x6f31015b PAUSED 回充门 `==1`。
- **时间戳**：thunk 0x6f30c8c0→FUN_6f154d40（QPC×频率 或 GetTickCount，e0231n/n2 raw）；模型沿 `frame(ts_ms)` 显式输入。

## 证据契约（实现面）

| 面 | 原版输入 | 前置 | 状态变化 | 输出 |
|---|---|---|---|---|
| 记录分发 | 记录 `{frame, pump_flag, slot, data, event_flags}` | 链非空、帧≠0x1e/0x1f | 0x10 门 `<1`+flags&0x100→latch [0x610]=1、泵槽改 1 | 站请求（join/state3/playing）+审计行 |
| 0x10/0x15 join | kind=载荷首 dword；描述符/网络字=**显式接缝**（事件+0x34 布局未证） | record(pump) 状态<1 | SetGameState→JOINED | 站返 bool |
| 0x1b GameStart | kind | record(pump) 状态==1 | 站→状态 3；**世界启动请求** | 帧尾 pending |
| 0x1c GameReady | kind | — | 站→PLAYING（走时门开） | 链信用/GameTick |
| 世界启动 | pending 请求 | 会话在局 | WorldRuntime 十三段终门 | Live 门求值 |
| 链级 Live | 世界启动成功 + ui_built + [0x610]==1 | 会话 WaitWorld | glue 相位机 world_start→Live | LiveEntryRecord（source=GameStart 记录链） |

## 未决项（保持 Pending/Unsupported，不猜）

1. 解析标志位 0x100 语义（0x6f83e290 内部置位条件未证）——记录侧显式 `event_flags` 输入承载。
2. 0x10/0x15 段 B 体（FUN_6f30cd70/FUN_6f3128d0/FUN_6f312930/0x6f83e290 全形/[env+0xac8..0xad4]/TempReplay 自启 FUN_6f2f3000）——只记审计，不实现。
3. join 描述符 0x2e dword 与网络字来源（事件+0x34/+0x18/+0x19 布局未证）——显式接缝（缺失=结构化拒）。
4. `[env+0x2288]` 状态 tag 初值/写方未证——链级 Live 记录为「未观测」（Option::None），不参与门。
5. 其余 0x2d 帧（0x01..0x31 除四站/两帧）——类名已识别、站体未建模=结构化 Unsupported。
6. ui 三指针域（camera/minimap/quickpos）仅探针可得：链级用 `lifecycle.ui_built()`（CGameUI ctor 域，E-0193 时序）作模型级等价；指针级核验归他机探针（LiveObservation 面不变）。

## 验证

- 定点：`cargo test -p war3 --test chain_live_e0231`；邻域 `frame_driver_e0231`/`world_entry_e0231`/`entry_cmdqueue_e0231`/`input_cmdqueue_e0174_e0210_e0219`/`save_complete_loop_e0231_e0213`/`live_state` 单测。
- 全局：`./war3rs.ps1 test`、`cargo check -p war3 --all-targets`、rustfmt。
- bin：`war3_game --map <BootyBay> --net-stream <file> --frames 6` → 逐帧 `phase=WaitWorld->Live`、SUMMARY `live=chain`；双跑逐字节相等。

## 实现注记（落码期新增判定，均有 raw 锚）

1. **站体槽恒 0**：走查体回调实参为 `cb(event, 0)`（e0231n raw 反汇编），第二参=字面 0；事件 `+0x10` 泵槽（EDX=EDI）只用于记录流槽选择/计量审计（`ChainRoute.slot` 落审计读数）。单机一致性：站事件非泵记录 `EDI=0`→槽 0，时钟门 `[env+0x278]` 恰为槽 0 记录。
2. **帧前事件走查**：`FUN_6f30ade0(env,0)`（`WorldTickHost::record_walk` 注）=时钟泵首记录链走查，先于走时门早退；故 `WorldEntryChain::frame` 头部步进队首**非帧族**记录（0x10/0x15/0x1b/0x1c 等，consumed=0 不补缓冲），0x1e/0x1f 计量记录仍归门内信用环（既有行为零变）。
3. **链记录 push=头插**（`CommandRecordChain::push` insert(0)，在库实现）：同帧多条记录到位序=逆序；本刀测试逐条步进避序反转，产品面每帧一条（`--net-stream` 行序=帧序）。
4. **首帧 delta**：`prev_ts_224c` 只在走时门内更新，门开首帧 delta=ts−0（如 ts=75 → 3 turn）——机械转录，不修复。
5. **入库附带**：`runtime_assembly_e0231.rs` 一处断言与 `world_events` 注册表漂移（20d48ef3 已把 jass-tick-execution 置 Closed，测试仍期望 Pending；HEAD 既有红），本刀按注册表单一源勘正。
