# P2-W 纯消费写码窗任务记录：E-0327 玩家 / 触发器·条件·事件 / 组·点·矩形·区域 / 计时器·时间四族清零（2026-12-03）

## 窗口身份与开工核对

- **轨道**：`TR-BATTLE`
- **性质**：纯消费写码窗（`P2-W`；零 REA job、零新 E-ID、零 `War3.exe` 启动/attach）
- **开工基线**：`HEAD = c21d28a2ebd64d8c4ae4c65a41ece0d2c06d1b98`（工作区干净，`git fetch` 已同步）
- **目标文件哈希核对**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
  - `evidence/summaries/e0327-player-trig-geom-timer-static.txt`：`3d8d62a57b1b8d9eeccc56b69c672bdd3b0b5292f11fb4e8fe6d3bf8f0bc4ab0`（199/199 PASS，一致）
  - `evidence/summaries/e0327-player-trig-geom-timer-emu.txt`：`5b7ccdea10ec7e9403d1d3841c7e4607b488a808266ffa6d136eb52d415b4512`（93/93 PASS，一致）
- **台账轮号核对**：开工时 `.zcode/plans/battle-parity-ledger.md` 末轮为 `R75`（`c21d28a2`），提交前 `git fetch` 复核轮号再顺延追加。

## 目标与证据依赖

- **消费证据 ID**：`E-0327`（`docs/evidence/e0327.md`，首批可落码契约 P1–P5 ＋ 两处对 `E-0245` 勘正），交叉引用 `E-0211`、`E-0245`、`E-0263`、`E-0267`、`E-0292`、`E-0318`（K-1）、`E-0323`（迷雾核 `0x6f1c3010`）、`E-0324`（D4 协程帧 `SoundWaitFrame` 与 D5 `VolumeGroup{Reset,SetVolume}`）。
- **四族缺口清零范围（全表 89 / `common.j` 87；其中 2 名 `VolumeGroup*` 已由 `doodad_audio_natives.rs` 入桥，本窗新入桥 87 名）**：
  1. **玩家族**（全表 57/57，`common.j` 55/55，本次新增 24 名，含 2 名 `TABLE_ONLY`：`GetPlayerStartLocationX/Y`）
  2. **触发器/条件/事件族**（全表 64/64，本次新增 32 名）
  3. **组/点/矩形/区域族**（全表 43/43，本次新增 23 名 ＋ 交叉验收 `VolumeGroupReset`/`VolumeGroupSetVolume` 2 名）
  4. **计时器/时间族**（全表 17/17，本次新增 8 名）

## 证据契约与验收输入/预期矩阵（写码前锁定）

### P1｜玩家属性、税率、25 臂得分与计数枚举（24 名）

| Native | 输入与前置 | 确定输出与副作用 | 验收向量（对应 `e0327-emu`） |
|---|---|---|---|
| `GetPlayerHandicap` / `GetPlayerHandicapXP` | `player`（空→`1.0f`） | 读 `[+0x29c]` / `[+0x2a4]`，初值 `1.0f` | A1.1, A1.2, A2.4, A3.3 |
| `SetPlayerHandicap` | `player`, `val: f32` | `\|cur - new\| < 0.001f (0x3a83126f)` 早退（零回调、不写）；否则记录单位遍历回调（U1 边界留存），再硬钳 `[0.01f (0x3c23d70a), 100.0f]` 写入 `+0x29c` | A2.1..A2.4 |
| `SetPlayerHandicapXP` | `player`, `val: f32` | 无早退，硬钳 `[0.01f, 100.0f]` 写入 `+0x2a4` | A3.1..A3.3 |
| `GetPlayerStartLocationX` / `Y` | `player`（空→`0.0f`） | `idx = [player+0x274]`，读 `start_locations[idx].x / y`（与 `(idx+4)*0x2c` 折叠等价） | A4.1..A4.3 |
| `ForcePlayerStartLocation` | `player`, `loc: i32` | 写 `start_loc_flags[loc].{fixed_c4=1, used_d4=1}`、`player.start_location=loc`、`player.start_loc_state_d0=1` | A4.4 |
| `GetPlayerColor` / `GetPlayerTeam` / `GetPlayers` | `player`（空→`0`） / 无参 | 读 `color(+0x264)` / `team(+0x278)` / `map_host.players(+0x44)` | A5.1..A5.3 |
| `SetPlayerName` / `SetPlayerOnScoreScreen` | `player`, `name` / `flag` | 写 `player.name(+0x24)` / `on_score_screen(+0x31c) = (flag != 0)` | A5.4 + 桥级单测 |
| `IsPlayerRacePrefSet` | `player`, `pref` | `(race_flags & pref & 0xffffffbf) != 0`（强制屏蔽 `0x40 USER_SELECTABLE`） | A5.5, A5.6 |
| `IsPlayerAlly` / `IsPlayerEnemy` | `p1`, `p2` | 查 `ALLIANCE_PASSIVE(0)` 位掩码；任一句柄空双方均返 `false` | A6.1..A6.3 |
| `GetPlayerTaxRate` / `SetPlayerTaxRate` | `src`, `dst`, `state`, `rate` | 仅受理 `state∈{1(GOLD),2(LUMBER)}`；`Set` 先检 `map_flags & 0x100` 锁门；写值无符号 `min(rate as u32, 100)`（`-1 → 100`） | A7.1, A7.2 |
| `GetPlayerScore` | `player`, `score_id` | `u32 >= 25` 或空玩家返 `0`；25 臂精确分派（`5..9` 直读、`11..13/16..18` `mul 0xcccccccd >> 35`、`14/15/19/20` 直读、`10=11+12`、`23=11+16`、`24=22+23+21`、`0..4/21/22` 统计表与 U2 边界） | A8.1, A8.2 |
| `ForceEnumPlayersCounted` | `force`, `filter`, `limit` | 清掩码与计数；遍历仅 `0..12`（排除中立 `12..15`，勘正 E-0245 #1）；独立计数 `+0x40` 无符号 `>= limit as u32` 止（`limit=0 → 0`，`limit=-1 → 无上限`）；非空 filter 走 P② 显式拒 | A9.1..A9.3 |
| `GetFilterPlayer` / `GetWinningPlayer` / `GetTournamentFinishNowPlayer` | 无参 | 槽 `8`（勘正 E-0245 #2）/ 门 `0x80200` 取槽 `3` / 门 `0x80302` 取 `[evtData+0x24]` 玩家槽 | B2.1, B9.2 + 桥级单测 |
| `IsMaskedToPlayer` / `IsLocationMaskedToPlayer` | `(x,y,p)` / `(loc,p)` | 槽 `>= 12` 或空句柄返 `false`；先经 `TerrainDomain::clamp_xy` 钳位再调 `camera_fog.fog.query_world_state == 1` | A10.1, A10.2 |

### P2｜触发器开关、清理、DefeatCondition 与 `GetEvent*` 门控核（29 名）

| Native | 输入与前置 | 确定输出与副作用 | 验收向量 |
|---|---|---|---|
| `EnableTrigger` / `DisableTrigger` / `IsTriggerEnabled` | `trig`（空→`false`） | 读写 `+0x64` 使能状态（同步 `TrigObj::Trigger.gate_kind_064`） | B1.1..B1.3 |
| `GetTriggerEvalCount` / `GetTriggerExecCount` / `ResetTrigger` | `trig`（空→`0`） | 读写/清零 `TrigObj::Trigger.{eval_count_058, exec_count_05c}` | B1.4, B1.5 |
| `TriggerWaitOnSleeps` / `IsTriggerWaitOnSleeps` | `trig`, `flag`（空→`false`） | 读写 `+0x78` | B1.6 |
| `DestroyBoolExpr` / `DestroyCondition` | `be` / `cf` | 记录 `vt+0x5c` 销毁请求 / 摘除条件缓存记录 | 桥级单测 |
| `TriggerClearConditions` / `TriggerRemoveCondition` / `TriggerRemoveAction` | `trig`, `(tc/ta)` | 清空或按包装句柄映射摘除 `TrigObj::Trigger.{conditions, actions}` 并记录销毁 | 桥级单测 |
| `CreateDefeatCondition` / `DefeatConditionSetDescription` / `DestroyDefeatCondition` | `()` / `(dfc, desc)` / `(dfc)` | 4CC `'+dfc' (0x2b646663)` 分配 / 写 `+0x28` 描述 / 摘除标记 | 桥级单测 |
| `GetTriggerWidget`(s1) / `GetTriggeringTrigger`(s2) / `GetTriggerEventId`(s6) | 无参 | 直读线程上下文槽 1 / 2 / 6 | B2.1 + 桥级单测 |
| `GetEventDamage` / `GetEventDamageSource` | 无参 | **无事件码门控**；`evtData` 在场时返 `+0x30 (f32)` / `+0x34`（`CAgentPtr == -1` 返 `0`） | B3.1..B3.3 |
| `GetEventDetectingPlayer` | 无参 | 门 `0x80237`，**原版 1.27 双支恒返 `0` bug** | B4.1 |
| `GetEventGameState` / `PlayerState` / `UnitState` | 无参 | 门 `0x80203 (<3)` / `0x8020b (<26)` / `0x8023b (<4)`，越界或不匹配返 `0` | B5.1..B5.3, B6.1..B6.2, B7.1..B7.2 |
| `GetEventTargetUnit` / `GetTriggeringRegion` | 无参 | 门 `0x8023c/0x8023d (60/61)` / `0x80205/0x80206 (5/6)` | B8.1, B9.1 |
| `GetEventPlayerChatString` / `Matched` | 无参 | 门 **`0x80260`**（拒绝 `0x80210`），命中返回对应串槽 | B10.1, B10.2 |

### P3｜协程休眠与联机同步帧原语（3 名）

| Native | 确定副作用 | 验收向量 |
|---|---|---|
| `TriggerSleepAction(dur)` | 写活跃帧 `+0x34 = 1`, `+0x38 = 0`, `+0x40 = dur` | B11.1 |
| `TriggerSyncStart()` | 写活跃帧 `+0x3c = 1` | B11.1 |
| `TriggerSyncReady()` | 记录 `CNetCommand 0xa0063` 同步屏障并写活跃帧 `+0x34 = 1`, `+0x38 = barrier_id`, `+0x40 = 0.0f`（U4 网络包体边界不猜） | 桥级单测 + 对齐 E-0324 `SoundWaitFrame` |

### P4｜Group / Location / Rect / Region / Blight 几何与空间核（23 ＋ 2 跨族复用 E-0324 D5）

| Native | 确定输出与副作用 | 验收向量 |
|---|---|---|
| `FirstOfGroup` / `GroupClear` | 返回 `groups[g].members.first()`（空/null→`0`）/ 清空 `members` | C1.1, C1.2 |
| `MoveLocation` / `DefineStartLocationLoc` | 直写 `loc.{x,y}`（不钳位）/ 写 `start_locations[idx] = {loc.x, loc.y, defined=true}` | C2.1, C2.2 |
| `GetLocationZ` | 空→`0.0f`；`max(terrain_z, walkable_z)`，无 walkable 返 `terrain_z` | C3.1..C3.3 |
| `GetRectCenterX` / `GetRectCenterY` | 空→`0.0f`；`soft_mul(soft_add(min, max), 0.5f)` | C4.1, C4.2 |
| `MoveRectTo` / `MoveRectToLoc` | 计算 `dx/dy` 平移 4 边，**不做地图边界钳位** | C5.1, C5.2 |
| `SetRect` / `SetRectFromLoc` / `RectFromLoc` | 先对两端点经 `TerrainDomain::clamp_xy` 钳至 `[min, max - 32.0f]` 再 `min/max` 折叠 | C6.1, C6.2 |
| `CreateRegion` / `RemoveRegion` / `Region{Add,Clear}{Cell,CellAtLoc,Rect}` / `Is{Point,Location}InRegion` | 4CC `'+rag'`；格量化 `trunc(floor(flush_div32(soft_sub(v, orig))))`；矩形 `maxX+1` / `maxY+1` 闭区间 | C7.1..C7.5 |
| `SetBlightRect` | 4 边按 `±64 + soft_fmod(128)` 对齐 128 格，写寻路位 `0x20` 并记录荒地格（U3 视觉刷写边界不猜） | C8.1 |
| `VolumeGroupReset` / `VolumeGroupSetVolume` | 交叉验收复用 `doodad_audio_natives.rs`（E-0324 D5） | 桥级交叉核验 |

### P5｜Timer 恢复/剩余/超时、TimedLife 全链与单位时间/转向（8 名）

| Native | 确定输出与副作用 | 验收向量 |
|---|---|---|
| `TimerGetTimeout` / `TimerGetRemaining` / `ResumeTimer` | 空→`0.0f`；读 `+0x48` / 运行态读实时剩余、暂停态读 `+0x50` / 暂停态重挂 `0x80272` 与原 `periodic`、运行态 no-op | D1.1..D1.6 |
| `SetUnitBlendTime` | 钳 `[0.0f, 1.0f]`；`\|v\| < 2.384185791015625e-7f (0x34800000)` 关混合，否则开混合并写值 | D2.1 |
| `SetUnitTimeScale` | 无钳位直写 `+0x300`；仅未暂停（`!paused`）时同步精灵 | D2.2 |
| `SetUnitFacingTimed` | `dur <= 0.1f` 转发 `SetUnitFacing`；否则 `deg*(π/180)` + `fold_angle` 最短弧 + `dur/0.03f` + 两道 `< 2e-7f (0x3456bf95)` 早退门后提交 `(target_rad, rate)` | D3.1..D3.3 |
| `UnitApplyTimedLife` / `UnitPauseTimedLife` | 7+1 族 4CC 路由（默认 `BTLF`）；置 `SUMMONED (4)`；人口退还门（`flags_64 & 0x200` 退 `-food` 并清 `0x300` 防重退）；`dur > 0` 置 `bit80` 挂 `0xd01c4`；暂停存 `+0xac/+0xa4` 停表、恢复重挂清 `+0xac`；到期 `bit80` 走 `SetWidgetLife(0.0f)` 致死 | D4.1..D4.7 |

## 未决项边界（严守 `e0327.md` U1–U4，不猜测）

- **U1**：`SetPlayerHandicap` 单位最大生命重算回调 `0x6f1da800 -> 0x6f64ca50` 的血量比例与上下限细节未证；消费侧记录回调事件与旧/新障碍值，不捏造单位血量公式。
- **U2**：`GetPlayerScore` 臂 `22`（`0x6f248bb0` 英雄得分聚合）与 `[player+0x2d0]` 各事件累加触发源未证；保留显式字段注入与只读读出面。
- **U3**：`SetBlightRect` 荒地视觉过渡刷写 `0x6f473a70` 与不死族建筑建造联动未证；更新 `PathGrid` `0x20` 位与荒地格网记录，不臆造渲染后端。
- **U4**：`TriggerSyncReady` `CNetCommand 0xa0063` 联机确认包载荷结构按立项留待联机阶段；headless 侧记录屏障并支持显式确认推进。

## 实现范围（本窗独占源码文件面）

- 新增：`crates/war3/src/world_runtime/player_trig_geom/{mod.rs, player.rs, trigger_event.rs, coroutine.rs, geom_region.rs, timer_unit.rs}`
- 新增：`crates/war3/src/script_runtime/player_trig_geom_natives.rs`
- 修改：`crates/war3/src/world_runtime.rs`、`crates/war3/src/script_runtime.rs`、`crates/war3/src/script_runtime/tick_exec.rs`、`crates/war3/tests/native_coverage_audit_e0211.rs`
- 新增测试：`crates/war3/tests/battle_player_trig_geom_e0327.rs`
- 文档同步：`docs/evidence/e0327.md`（认领与消费注记）、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`

## 验证结果（隔离树干净基线实录；聚焦口径，全量未跑）

- **验证环境**：因主目录同时存在多窗并行在途改动，按多窗验证纪律在 `.local/iso-p2w-e0327/` 建立基于 `HEAD` 的纯本窗隔离树（`testdata` 经 PowerShell Junction 挂载，独立 `CARGO_TARGET_DIR`，日志留存 `.local/p2w-logs/`）。
- **`cargo check --workspace --all-targets`**：`EXIT=0`（本窗新增/修改模块零错误、零警告）。
- **单文件 `rustfmt --edition 2021 --check`**：本窗 13 个 Rust 文件全部 `EXIT=0`。
- **聚焦五测试套件（52/52 全绿，0 failed，0 ignored）**：
  - `battle_player_trig_geom_e0327`：**6 passed / 0 failed**（双摘要 LF SHA-256 锚＋7 组入口 VA SHA-1 纯 Rust 复算＋A1–A10 / B1–B11 / C1–C8 / D1–D4 共 93/93 真字节向量逐项桥级对拍＋89 名空参烟测）
  - `native_coverage_audit_e0211`：**12 passed / 0 failed**（四族清零锁：`玩家` 57/57、`触发器/条件/事件` 64/64、`组/点/矩形/区域` 43/43、`计时器/时间` 17/17 均 `TableUnsupported=0`；全表有臂 `958/1291`、`common.j` 有臂 `952/1160`）
  - `jass_tick_exec_e0211_e0231`：**18 passed / 0 failed**（退役已入桥样本 `FirstOfGroup`，改用 `CaptainAtGoal` 维持表内未转录拒守卫）
  - `battle_state_e0211_e0231`：**11 passed / 0 failed**
  - `evidence_index_format`：**5 passed / 0 failed**（含本窗 `docs/EVIDENCE.md` 增量验证）
- **未跑项声明**：本窗为单刀消费聚焦口径，全量 `./war3rs.ps1 test` 与 `./war3rs.ps1 build` 未跑。

