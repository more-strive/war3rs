# JGAP-Q1-W 触发器注册族型门返面消费刀任务记录（2026-12-07，对局线）

## 目标

消费 E-0269 增补（JGAP-EV）Q1：注册链①型门（FUN_6f1d1410）失败的 21 站返面落 native
边界——门拒统一返回空事件句柄（EAX=0），不产生注册副作用；底层
`TriggerEventReject::TriggerNotResolved` 门与工程侧 `RegistrationRejected` journal 沿守，
每失败恰记一次且 VA=实际入口。开工基 `01be5493`。

## 证据契约（先于代码）

- **证据锚**：
  - `docs/evidence/e0269.md`「增补（JGAP-EV 2026-12-06 纯取证窗）」Q1 节（21 名逐站
    「门拒→返回值」表：15 显式 `xor eax,eax`→0；3 继承形 null 支直 ret
    （VariableEvent/TimerEvent/GameStateEvent，EAX=解析器 null=0）；3 区域族
    （UnitInRange/EnterRegion/LeaveRegion）双解析无短路 join `xor eax,eax`→0；
    全 21 名门后零写副作用（SEH 序言除外））。
  - `evidence/summaries/jgap-ev-static.txt` §Q1（sha256 `73eda1d1a9799fa5…`，91/91 PASS；
    逐站 VA＋asm 通道＋raw 通道交叉）。
  - raw `evidence/raw/out-20261114140437-e0211q-register-family-iw92.json`（本窗开工核验：
    `content[].text` JSON 解析，`normalized_result` 21/21 `status=ok`、subject digest
    `e04d1716…0c3a` 与基准同、21 体全含 `FUN_6f1d1410` 引用、VA 集与
    `REGISTRATION_FAMILY` 全对合）。
  - 取证窗任务档 `.zcode/plans/battle-jgap-ev-20261206.md`（Q1 定谳摘要§1）。
- **基准身份**：War3.exe `487622df…`／Game.dll `e04d1716…` 开工 PowerShell Get-FileHash
  复核吻合（testdata/WarcraftIIIFrozenThrone）。
- **契约条目**：
  1. native 边界映射：`TriggerEventReject::TriggerNotResolved`（含
     `GameStateEventReject::TriggerNotResolved` 防御位）→ `Ok(handle_slot(0))`
     （kind=HANDLE、值 0＝空事件句柄）。registry 层门不改（`trigger_events.rs`/
     `variable_events.rs` 的 `TriggerNotResolved` 判定沿守——「复用底层门」）。
  2. 副作用红线：门拒前后 registry（事件注册表）、GameState 专属登记
     （`GameStateEventRegistry`）、timers 表、点火目标（`targets`）均零新增——测试经
     journal（零 `Family1Armed`/`Registered` 边）＋新只读 accessor
     `game_state_subscriptions()` 核。
  3. journal：每次失败恰一 `RegistrationRejected { native, va }`；VA 单源=
     `REGISTRATION_FAMILY` 行 VA（本刀订正 TimerEvent/UnitEvent 两专臂旧
     `va::FN_SUB_TIMER_EVENT`=订阅体 0x6f25cce0 误锚→实际入口 0x6f1f9d60/0x6f1fa060）。
  4. 范围外（各自证据契约处理，本刀不动）：③值域门返面（e0253 §3 三名已载 inline
     cmp/jmp→0——消费归后续窗）、事件源挂接、点火逻辑、区域缺席返面（E-0267 §6
     RegionAbsent→空句柄沿守）、版本窗 `VersionSupported`、光照窗 FX 环境。

## 实现范围

- `crates/war3/src/script_runtime/tick_exec/native/timers.rs`：三处门拒返面改映射——
  ①`TriggerRegisterTimerEvent` 专臂 Err→journal(实际入口 VA)＋`Ok(handle_slot(0))`；
  ②`TriggerRegisterUnitEvent` 专臂 register Err 同改（值域外早返沿守不动）；
  ③通用臂 `Err(TriggerNotResolved)`→journal＋空句柄（`UnknownNative` 不造面拒、
  `Domain` 结构化拒、`RegionAbsent` 空句柄三条沿守）；GameStateEvent 双登记防御位
  TriggerNotResolved→空句柄（OutOfDomain 结构化拒沿守），VA 改 `nat.va` 单源。
- `crates/war3/src/script_runtime/tick_exec/state.rs`：新增只读 accessor
  `game_state_subscriptions()`（Q1 副作用验收观察面）。

## 验收输入与预期（先红后绿基线=改动前行为）

| # | 输入 | 预期（Q1 后） |
|---|---|---|
| a | 21 名 × {零句柄, 错误类型句柄(timer)}×值域内枚举 过 `try_call` | `Ok(HANDLE 0)`；journal 每次恰 +1 `RegistrationRejected{native=名, va=nat.va}`；registry/GameState 登记零新增、零 `Family1Armed` |
| b | 21 名 × 有效触发器（值域内枚举/非零 region） | 既有 `registration_family_bridge_all_21` 21/21 注册不动 |
| c | GameEvent(有效触发器, 0xb) | 结构化拒沿守（Err，anchor=0x6f1f9570，what 含「值域门」） |
| d | EnterRegion/LeaveRegion(有效触发器, region=0) | `Ok(HANDLE 0)`＋journal（E-0267 §6 沿守） |
| e | GameStateEvent(死句柄 0xdead,…) | 旧「Err 锚 0x6f1f9650」断言改「`Ok` 空句柄＋journal(va=0x6f1f9650)＋零登记」；`gate_pause…` rejected 计数仍 3（两 Domain＋一门拒） |
| f | 审计空参探针 | Trackable 两名分类 ArmedReject→ArmedOk（35,35 全 ArmedOk、拒绝集空）；全表锁（零 TableUnsupported）不受影响（注释明示不锁分配） |

## 验证口径

定向：`trigger_events_e0211`、`trigger_journal_e0211_e0231`、`jass_tick_exec_e0211_e0231`、
`native_coverage_audit_e0211`、`cargo check -p war3`；登记证据索引后加跑
`evidence_index_format`。触及文件 rustfmt。**全量未跑（多窗口令 2026-12-05）**。

## 验证结果（实际输出）

- `cargo check -p war3`：Finished dev profile 零错（22 警告均他窗既有文件
  unit_decay/production 等，非本刀触及）。
- 定向四套件（主目录实跑，终验轮）：`trigger_events_e0211` **11/11**、
  `trigger_journal_e0211_e0231` **5/5**、`jass_tick_exec_e0211_e0231` **20/20**
  （含新测 `registration_gate_reject_returns_empty_handle_all_21`）、
  `native_coverage_audit_e0211` **15/15**——均 `test result: ok` 0 failed。
- 同域回归 `battle_doodad_audio_e0324` 4/4（Trackable 两名行为变化域）。
- 审计全表读数：**ArmedOk 1179／ArmedReject 112／TableUnsupported 0／NotInTable 0／
  Panic 0**（common.j 1160＝1130/30）；拒因直方图零「型门/注册链」条目＝注册族
  20 名 ArmedReject 清零；对 JGAP-EV 班 1157/134 的差 −22 中 −20＝本刀、−2＝并行窗
  同期落码（非本刀归属，如实注记）。
- 五触及文件 `rustfmt --check` clean（CRLF 两件 state.rs/trigger_journal 恢复 CRLF 后
  复核）；e0269.md 追加块转 CRLF（w/crlf 复核）。
- `evidence_index_format`：4/5 过＋1 红＝**E-0313 增补段 55 字超限（并行光照窗在途
  增量，非本刀行）**；本刀 E-0269 新段 37 字合规（机械复算＋测试其余四判据全过）。
  归属窗收口时自行修列。期间遇一次 LNK1104＝共享 target 与并行窗构建撞车，重试
  收敛（在档配方）。
- 号位注记：并行 Q8VER-W 窗先行认领 **R134**（VersionSupported Q8 消费，工作树在途），
  本窗让号取 **R135**。

## 未决项

- ③值域门返面：e0253 §3 三名（GameEvent/PlayerEvent/PlayerStateEvent）已载返 0，
  其余各族 raw 在库同构未逐——统一消费归后续取证/写码循环（本刀不冒充）。
- GameStateEvent 双登记次序（register_binds 先行成功→game_state_events.register 失败时
  主表已落一行）＝现行行为，值域门域沿守；型门拒路径前置同检实际不可达（防御位）。
- UnitEvent 专臂值域外早返无 journal＝现行行为（与通用臂 Domain 拒 journal+Err 不一致
  ）——值域门域沿留，本刀不并。

## 收班

- 提交：**10a20a7c**（files changed=10 回读核对＝五码件 timers/state/三测试＋
  e0269.md 消费注记＋本任务记录＋三共享文档 BLOBFILE 净增量 8/2/2 行；基链
  `01be5493`→`a78c8e14`（refactor-arch 刀）→**`5f32dc45`（blob 构造基，
  Q8VER-W R134 已入库）**→`2711e529`（Q8VER 收班节仅动其任务记录——三共享
  文档内容与 5f32dc45 同基，零回退）→`10a20a7c`；window_stage CAS 一次过）。
- 收班 HEAD（10a20a7c）复跑：`trigger_events_e0211` 11/11＋
  `trigger_journal_e0211_e0231` 5/5＋`jass_tick_exec_e0211_e0231` 20/20＋
  `native_coverage_audit_e0211` 15/15 全绿。
- SKIP-WORKTREE-SYNC 三件判读：台账盘面＝陈旧基（缺已入库 R133/R134/R135 三节，
  后窗按 HEAD 字节重建配方——BLOBFILE 提交不回写盘面惯例）；EVIDENCE 盘面余
  E-0229/E-0313 两行＝并行光照窗在途增量（E-0313 增补段 55 字超限同源，归属窗
  收口自修）；TRACKS 本刀 TR-BATTLE 行盘面==HEAD 同字节实测。
- 号位：R135（Q8VER-W 先行认领 R134，本窗让号）；零新 E-ID、零 REA job、
  零 War3.exe 启动/attach、零运行期探针。
- 中间件清理：`.local/jgap-q1-w/`（三 blob＋提交消息——git 与本记录可再生）。
